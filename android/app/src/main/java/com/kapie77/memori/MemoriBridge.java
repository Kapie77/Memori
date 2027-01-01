// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - ponte entre o Rust e o Android: arquivos via SAF, notificações,
// áudio, abertura de links, alarmes e ações das notificações.

package com.kapie77.memori;

import android.app.Activity;
import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.drawable.Icon;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.lang.ref.WeakReference;
import java.util.HashMap;
import java.util.Map;

public final class MemoriBridge {
    static {
        System.loadLibrary("memori");
    }

    static final String EXTRA_ACTION = "memori_action";
    private static final String CHANNEL_ID = "memori_reminders";
    private static final int ALARM_REQUEST = 7001;
    private static final int NOTIFICATION_ID = 1001;

    private static volatile Context appContext;
    private static volatile WeakReference<MainActivity> activityRef = new WeakReference<>(null);
    private static volatile boolean foreground = false;

    private static final Map<Integer, PendingOp> pendingOps = new HashMap<>();
    private static final Object playerLock = new Object();
    private static MediaPlayer player;

    private static final class PendingOp {
        final boolean save;
        final String name;
        final String tempPath;

        PendingOp(boolean save, String name, String tempPath) {
            this.save = save;
            this.name = name;
            this.tempPath = tempPath;
        }
    }

    private MemoriBridge() {}

    // ---------------------------------------------------------------------
    // Métodos nativos implementados em Rust (src/android.rs)
    // ---------------------------------------------------------------------

    static native void nativeSetPaths(String data, String cache);
    static native void nativeOnFileResult(int request, String result);
    static native void nativeOnAction(String action);
    static native void nativeOnAlarm();
    static native void nativeOnImeAction(int action);
    static native void nativeOnInsets(int left, int top, int right, int bottom);

    // ---------------------------------------------------------------------
    // Ciclo de vida / contexto
    // ---------------------------------------------------------------------

    public static void setContext(Context context) {
        if (context == null) {
            return;
        }
        Context app = context.getApplicationContext();
        appContext = app != null ? app : context;
        ensureChannel();
    }

    public static void setActivity(MainActivity activity) {
        activityRef = new WeakReference<>(activity);
    }

    public static void clearActivity(MainActivity activity) {
        MainActivity current = currentActivity();
        if (current == null || current == activity) {
            activityRef = new WeakReference<>(null);
        }
    }

    private static MainActivity currentActivity() {
        return activityRef.get();
    }

    public static void setForeground(boolean value) {
        foreground = value;
    }

    /** Chamado pelo Rust para saber se o app está visível. */
    public static boolean isAppForeground() {
        return foreground;
    }

    /** Publica os diretórios internos e a referência da classe para o Rust. */
    static void publishPaths(Context context) {
        ensureChannel();
        if (context == null) {
            return;
        }
        nativeSetPaths(
                context.getFilesDir().getAbsolutePath(),
                context.getCacheDir().getAbsolutePath());
    }

    static void onAlarmFromReceiver() {
        Context context = appContext;
        if (context == null) {
            return;
        }
        publishPaths(context);
        nativeOnAlarm();
    }

    // ---------------------------------------------------------------------
    // Notificações
    // ---------------------------------------------------------------------

    private static void ensureChannel() {
        Context context = appContext;
        if (context == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationManager nm =
                    (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
            if (nm == null || nm.getNotificationChannel(CHANNEL_ID) != null) {
                return;
            }
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID,
                    context.getString(R.string.app_name),
                    NotificationManager.IMPORTANCE_HIGH);
            channel.setDescription("Memori");
            channel.setSound(null, null);
            channel.enableVibration(true);
            channel.setShowBadge(true);
            nm.createNotificationChannel(channel);
        }
    }

    private static int pendingFlags() {
        return PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE;
    }

    private static PendingIntent actionIntent(Context context, int requestCode, String action) {
        Intent intent = new Intent(context, MainActivity.class);
        intent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        intent.putExtra(EXTRA_ACTION, action);
        return PendingIntent.getActivity(context, requestCode, intent, pendingFlags());
    }

    /** Mostra a notificação local. O som é tocado à parte por playSound(). */
    public static void notifyReminder(
            String id,
            String title,
            String body,
            String doneLabel,
            String openLabel,
            boolean checkAction) {
        Context context = appContext;
        if (context == null) {
            return;
        }
        ensureChannel();
        NotificationManager nm =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        int base = id != null ? id.hashCode() : 0;
        PendingIntent open = actionIntent(context, base ^ 0x51, "open");

        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(context, CHANNEL_ID)
                : new Notification.Builder(context);
        builder.setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
                .setContentTitle(title)
                .setContentText(body)
                .setStyle(new Notification.BigTextStyle().bigText(body))
                .setContentIntent(open)
                .setAutoCancel(true)
                .setWhen(System.currentTimeMillis())
                .setShowWhen(true)
                .setCategory(Notification.CATEGORY_REMINDER)
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .setPriority(Notification.PRIORITY_HIGH)
                .setSound(null);

        if (checkAction) {
            PendingIntent done = actionIntent(context, base ^ 0x52, "check:" + id);
            builder.addAction(new Notification.Action.Builder(
                    Icon.createWithResource(context, android.R.drawable.ic_menu_agenda),
                    doneLabel,
                    done).build());
        }
        PendingIntent openAction = actionIntent(context, base ^ 0x53, "open");
        builder.addAction(new Notification.Action.Builder(
                Icon.createWithResource(context, android.R.drawable.ic_menu_view),
                openLabel,
                openAction).build());

        try {
            nm.notify(id, NOTIFICATION_ID, builder.build());
        } catch (SecurityException ignored) {
            // Sem POST_NOTIFICATIONS: o app ainda toca o som e registra o histórico.
        }
    }

    public static void cancelNotification(String id) {
        Context context = appContext;
        if (context == null || id == null) {
            return;
        }
        NotificationManager nm =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm != null) {
            nm.cancel(id, NOTIFICATION_ID);
        }
    }

    // ---------------------------------------------------------------------
    // Som e links
    // ---------------------------------------------------------------------

    public static void playSound(final String path, final float volume) {
        if (path == null || path.isEmpty()) {
            return;
        }
        final float clampedVolume = Math.max(0f, Math.min(1f, volume));
        runOnMain(() -> {
            synchronized (playerLock) {
                try {
                    if (player != null) {
                        try {
                            player.stop();
                        } catch (Exception ignored) {
                        }
                        player.release();
                        player = null;
                    }
                } catch (Exception ignored) {
                }
                if (clampedVolume <= 0f) {
                    return;
                }
                try {
                    final MediaPlayer mp = new MediaPlayer();
                    mp.setAudioAttributes(new AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_ALARM)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build());
                    mp.setDataSource(path);
                    mp.prepare();
                    mp.setVolume(clampedVolume, clampedVolume);
                    mp.setOnCompletionListener(mediaPlayer -> {
                        synchronized (playerLock) {
                            if (player == mediaPlayer) {
                                mediaPlayer.release();
                                player = null;
                            }
                        }
                    });
                    player = mp;
                    mp.start();
                } catch (Exception ignored) {
                }
            }
        });
    }

    public static void openUrl(final String url) {
        if (url == null || url.isEmpty()) {
            return;
        }
        runOnMain(() -> {
            Context context = appContext;
            if (context == null) {
                return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                context.startActivity(intent);
            } catch (Exception ignored) {
            }
        });
    }

    // ---------------------------------------------------------------------
    // Alarmes
    // ---------------------------------------------------------------------

    public static void scheduleAlarm(long triggerAtMillis) {
        Context context = appContext;
        if (context == null) {
            return;
        }
        AlarmManager am = (AlarmManager) context.getSystemService(Context.ALARM_SERVICE);
        if (am == null) {
            return;
        }
        Intent intent = new Intent(context, ReminderAlarmReceiver.class);
        PendingIntent pi = PendingIntent.getBroadcast(
                context, ALARM_REQUEST, intent, pendingFlags());
        if (triggerAtMillis <= 0) {
            am.cancel(pi);
            return;
        }
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                if (am.canScheduleExactAlarms()) {
                    am.setExactAndAllowWhileIdle(
                            AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
                } else {
                    am.setAndAllowWhileIdle(
                            AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
                }
            } else {
                am.setExactAndAllowWhileIdle(
                        AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            }
        } catch (SecurityException ignored) {
            try {
                am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            } catch (Exception ignoredAgain) {
            }
        }
    }

    // ---------------------------------------------------------------------
    // Storage Access Framework (selecionar / salvar arquivos)
    // ---------------------------------------------------------------------

    private static void runOnMain(Runnable action) {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            action.run();
        } else {
            new Handler(Looper.getMainLooper()).post(action);
        }
    }

    /** Abre o seletor de arquivos. Resultado: caminho absoluto em cacheDir/memori-pick. */
    public static void pickFile(final int request, final String mime) {
        runOnMain(() -> {
            MainActivity activity = currentActivity();
            if (activity == null) {
                nativeOnFileResult(request, "err:Activity indisponível");
                return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                String type = (mime == null || mime.isEmpty()) ? "*/*" : mime;
                intent.setType(type);
                intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                synchronized (pendingOps) {
                    pendingOps.put(request, new PendingOp(false, null, null));
                }
                activity.startActivityForResult(intent, request);
            } catch (Exception error) {
                nativeOnFileResult(request, "err:" + describe(error));
            }
        });
    }

    /** Abre o salvador de arquivos, copiando o temporário escolhido pelo Rust. */
    public static void saveFile(
            final int request,
            final String name,
            final String mime,
            final String tempPath) {
        runOnMain(() -> {
            MainActivity activity = currentActivity();
            if (activity == null) {
                nativeOnFileResult(request, "err:Activity indisponível");
                return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                String type = (mime == null || mime.isEmpty())
                        ? "application/octet-stream"
                        : mime;
                intent.setType(type);
                intent.putExtra(Intent.EXTRA_TITLE, name);
                synchronized (pendingOps) {
                    pendingOps.put(request, new PendingOp(true, name, tempPath));
                }
                activity.startActivityForResult(intent, request);
            } catch (Exception error) {
                nativeOnFileResult(request, "err:" + describe(error));
            }
        });
    }

    static void handleActivityResult(int request, int resultCode, Intent data) {
        PendingOp op;
        synchronized (pendingOps) {
            op = pendingOps.remove(request);
        }
        if (op == null) {
            return;
        }
        if (resultCode != Activity.RESULT_OK || data == null || data.getData() == null) {
            nativeOnFileResult(request, "");
            return;
        }
        final PendingOp pending = op;
        final Uri uri = data.getData();
        Thread thread = new Thread(() -> {
            try {
                if (pending.save) {
                    saveResult(request, pending, uri);
                } else {
                    pickResult(request, uri);
                }
            } catch (Exception error) {
                nativeOnFileResult(request, "err:" + describe(error));
            }
        }, "memori-saf-io");
        thread.start();
    }

    private static void pickResult(int request, Uri uri) throws Exception {
        Context context = appContext;
        if (context == null) {
            throw new IOException("Contexto indisponível");
        }
        String displayName = queryDisplayName(context, uri);
        String safe = preserveDisplayName(displayName);
        File dir = new File(context.getCacheDir(), "memori-pick/" + request);
        if (!dir.exists() && !dir.mkdirs()) {
            throw new IOException("Falha ao criar pasta temporária");
        }
        File dest = new File(dir, safe);
        try (InputStream in = context.getContentResolver().openInputStream(uri);
             OutputStream out = new FileOutputStream(dest)) {
            if (in == null) {
                throw new IOException("Falha ao abrir o arquivo escolhido");
            }
            copy(in, out);
        }
        nativeOnFileResult(request, dest.getAbsolutePath());
    }

    private static void saveResult(int request, PendingOp pending, Uri uri) throws Exception {
        Context context = appContext;
        if (context == null) {
            throw new IOException("Contexto indisponível");
        }
        File source = new File(pending.tempPath);
        if (!source.exists()) {
            throw new IOException("Arquivo temporário ausente");
        }
        ContentResolver resolver = context.getContentResolver();
        OutputStream out = null;
        IOException last = null;
        for (int attempt = 0; attempt < 12 && out == null; attempt++) {
            try {
                out = resolver.openOutputStream(uri, "wt");
                if (out == null) {
                    out = resolver.openOutputStream(uri, "w");
                }
            } catch (Exception error) {
                last = error instanceof IOException
                        ? (IOException) error
                        : new IOException(describe(error));
            }
            if (out == null) {
                try {
                    Thread.sleep(100);
                } catch (InterruptedException ignored) {
                }
            }
        }
        if (out == null) {
            throw last != null ? last : new IOException("Falha ao abrir o destino");
        }
        try (InputStream in = new FileInputStream(source); OutputStream target = out) {
            copy(in, target);
            target.flush();
        }
        String displayName = queryDisplayName(context, uri);
        if (displayName == null || displayName.isEmpty()) {
            displayName = pending.name != null ? pending.name : "arquivo";
        }
        nativeOnFileResult(request, "ok:" + displayName);
    }

    private static void copy(InputStream in, OutputStream out) throws IOException {
        byte[] buffer = new byte[64 * 1024];
        int read;
        while ((read = in.read(buffer)) > 0) {
            out.write(buffer, 0, read);
        }
    }

    private static String queryDisplayName(Context context, Uri uri) {
        try (Cursor cursor = context.getContentResolver().query(
                uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (index >= 0) {
                    return cursor.getString(index);
                }
            }
        } catch (Exception ignored) {
        }
        return null;
    }

    private static String preserveDisplayName(String name) {
        if (name == null) {
            return "arquivo";
        }
        String cleaned = name.replace('/', '_').replace('\\', '_').replace('\0', '_').trim();
        if (cleaned.isEmpty()) {
            cleaned = "arquivo";
        }
        if (cleaned.length() > 120) {
            int dot = cleaned.lastIndexOf('.');
            String ext = (dot > 0 && cleaned.length() - dot <= 12)
                    ? cleaned.substring(dot)
                    : "";
            cleaned = cleaned.substring(0, 120 - ext.length()) + ext;
        }
        return cleaned;
    }

    private static String describe(Throwable error) {
        String message = error.getMessage();
        return (message == null || message.isEmpty()) ? error.toString() : message;
    }
}
