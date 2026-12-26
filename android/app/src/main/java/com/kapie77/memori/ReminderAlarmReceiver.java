// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77

package com.kapie77.memori;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

public class ReminderAlarmReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        MemoriBridge.setContext(context);
        final PendingResult pending = goAsync();
        Thread thread = new Thread(() -> {
            try {
                MemoriBridge.onAlarmFromReceiver();
            } finally {
                pending.finish();
            }
        }, "memori-alarm");
        thread.start();
    }
}
