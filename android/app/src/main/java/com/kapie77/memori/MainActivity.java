// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77

package com.kapie77.memori;

import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.inputmethod.EditorInfo;

import androidx.core.graphics.Insets;
import androidx.core.view.WindowInsetsCompat;

import com.google.androidgamesdk.GameActivity;
import com.google.androidgamesdk.gametextinput.InputConnection;
import com.google.androidgamesdk.gametextinput.Listener;
import com.google.androidgamesdk.gametextinput.State;

import java.lang.reflect.Field;

public class MainActivity extends GameActivity {
    private static final int REQUEST_NOTIFICATIONS = 1001;
    private boolean imeActionHookInstalled = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        MemoriBridge.setContext(this);
        MemoriBridge.setActivity(this);
        MemoriBridge.publishPaths(this);
        super.onCreate(savedInstanceState);
        installImeActionHook();
        handleIntent(getIntent());
        requestNotificationPermission();
    }

    /**
     * Envolve o listener do InputConnection do GameActivity para receber o
     * botão de ação do teclado (Done/Search) e repassá-lo ao Rust, já que o
     * winit descarta eventos TextAction.
     */
    private void installImeActionHook() {
        if (imeActionHookInstalled || mSurfaceView == null) {
            return;
        }
        try {
            Field field = mSurfaceView.getClass().getDeclaredField("mInputConnection");
            field.setAccessible(true);
            InputConnection connection = (InputConnection) field.get(mSurfaceView);
            if (connection == null) {
                return;
            }
            Listener original = connection.getListener();
            if (original == null || original instanceof ImeActionListener) {
                return;
            }
            connection.setListener(new ImeActionListener(original));
            imeActionHookInstalled = true;
        } catch (Throwable ignored) {
        }
    }

    private final class ImeActionListener implements Listener {
        private final Listener delegate;

        ImeActionListener(Listener delegate) {
            this.delegate = delegate;
        }

        @Override
        public void stateChanged(State state, boolean dismissImeOnCommit) {
            delegate.stateChanged(state, dismissImeOnCommit);
        }

        @Override
        public void onImeInsetsChanged(Insets insets) {
            delegate.onImeInsetsChanged(insets);
        }

        @Override
        public void onSoftwareKeyboardVisibilityChanged(boolean isVisible) {
            delegate.onSoftwareKeyboardVisibilityChanged(isVisible);
        }

        @Override
        public void onEditorAction(int actionCode) {
            if (actionCode != EditorInfo.IME_ACTION_NONE
                    && actionCode != EditorInfo.IME_ACTION_UNSPECIFIED) {
                MemoriBridge.nativeOnImeAction(actionCode);
            } else {
                delegate.onEditorAction(actionCode);
            }
        }
    }

    @Override
    public WindowInsetsCompat onApplyWindowInsets(View view, WindowInsetsCompat insets) {
        WindowInsetsCompat result = super.onApplyWindowInsets(view, insets);
        try {
            Insets bars = insets.getInsets(
                    WindowInsetsCompat.Type.systemBars()
                            | WindowInsetsCompat.Type.displayCutout()
                            | WindowInsetsCompat.Type.ime());
            MemoriBridge.nativeOnInsets(bars.left, bars.top, bars.right, bars.bottom);
        } catch (Throwable ignored) {
        }
        return result;
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        handleIntent(intent);
    }

    private void handleIntent(Intent intent) {
        if (intent == null) {
            return;
        }
        String action = intent.getStringExtra(MemoriBridge.EXTRA_ACTION);
        if (action != null && !action.isEmpty()) {
            MemoriBridge.nativeOnAction(action);
        }
    }

    private void requestNotificationPermission() {
        if (Build.VERSION.SDK_INT >= 33) {
            if (checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                    != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(
                        new String[]{"android.permission.POST_NOTIFICATIONS"},
                        REQUEST_NOTIFICATIONS);
            }
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        MemoriBridge.setForeground(true);
    }

    @Override
    protected void onPause() {
        MemoriBridge.setForeground(false);
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        MemoriBridge.clearActivity(this);
        super.onDestroy();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        MemoriBridge.handleActivityResult(requestCode, resultCode, data);
    }
}
