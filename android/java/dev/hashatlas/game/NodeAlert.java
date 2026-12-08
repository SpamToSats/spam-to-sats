package dev.hashatlas.game;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;

/**
 * The "node is down" notification. The game knows when the node will fail, so
 * on leaving it sets one alarm for that moment; coming back cancels it.
 * Pending alarms are persisted so they are restored after a device reboot.
 */
public final class NodeAlert extends BroadcastReceiver {
    private static final String CHANNEL = "farm";
    private static final String PREFS = "node_alert";
    private static final int ID = 1;

    private static PendingIntent alarm(Context c, String title, String text, boolean es) {
        Intent i = new Intent(c, NodeAlert.class);
        if (title != null) i.putExtra("title", title).putExtra("text", text).putExtra("es", es);
        return PendingIntent.getBroadcast(c, 0, i, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }
    private static void savePending(Context c, long at, String title, String text, boolean es) {
        c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
                .putLong("at", at).putString("title", title).putString("text", text).putBoolean("es", es).apply();
    }
    private static void clearPending(Context c) {
        c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().clear().apply();
    }
    private static void arm(Context c, long at, String title, String text, boolean es) {
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(CHANNEL, es ? "Avisos de la granja" : "Farm alerts", NotificationManager.IMPORTANCE_HIGH));
        AlarmManager am = c.getSystemService(AlarmManager.class);
        am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarm(c, title, text, es));
    }
    /** `spec` is Native.nodeAlert(): "seconds\ntitle\ntext", or empty for none. */
    static void schedule(Context c, String spec, boolean es) {
        cancel(c);
        if (spec == null || spec.isEmpty()) return;
        String[] p = spec.split("\n", 3);
        if (p.length < 3) return;
        long secs;
        try { secs = Long.parseLong(p[0]); } catch (NumberFormatException e) { return; }
        // A little after the fault, and never the instant the player leaves.
        long at = System.currentTimeMillis() + Math.max(secs, 20) * 1000L + 5000L;
        savePending(c, at, p[1], p[2], es);
        arm(c, at, p[1], p[2], es);
    }
    static void cancel(Context c) {
        clearPending(c);
        c.getSystemService(AlarmManager.class).cancel(alarm(c, null, null, true));
        c.getSystemService(NotificationManager.class).cancel(ID);
    }

    /** Show an alert right now. */
    static void show(Context c, String title, String text, boolean es) {
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(CHANNEL, es ? "Avisos de la granja" : "Farm alerts", NotificationManager.IMPORTANCE_HIGH));
        Intent open = new Intent(c, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        PendingIntent tap = PendingIntent.getActivity(c, 0, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Notification n = new Notification.Builder(c, CHANNEL)
                .setSmallIcon(android.R.drawable.stat_sys_warning)
                .setColor(0xffffb547)
                .setContentTitle(title).setContentText(text)
                .setStyle(new Notification.BigTextStyle().bigText(text))
                .setContentIntent(tap).setAutoCancel(true).build();
        try { nm.notify(ID, n); } catch (SecurityException ignored) {}
    }

    @Override public void onReceive(Context c, Intent i) {
        if (i != null && Intent.ACTION_BOOT_COMPLETED.equals(i.getAction())) {
            SharedPreferences sp = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
            long at = sp.getLong("at", 0);
            String title = sp.getString("title", null), text = sp.getString("text", null);
            boolean es = sp.getBoolean("es", true);
            if (at <= 0 || title == null || text == null) return;
            if (at <= System.currentTimeMillis()) {
                clearPending(c);
                show(c, title, text, es);
            } else {
                arm(c, at, title, text, es);
            }
            return;
        }
        String title = i != null ? i.getStringExtra("title") : null;
        String text = i != null ? i.getStringExtra("text") : null;
        if (title == null) return;
        clearPending(c);
        show(c, title, text, i.getBooleanExtra("es", true));
    }
}
