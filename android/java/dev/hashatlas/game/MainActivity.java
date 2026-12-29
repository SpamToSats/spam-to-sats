package dev.hashatlas.game;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.res.AssetFileDescriptor;
import android.graphics.*;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.media.SoundPool;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.SparseArray;
import android.view.*;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityNodeProvider;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONException;

/**
 * Android bridge for Spam to Sats. The Rust library owns all game state, layout
 * and rules; this class draws its display list on a Canvas, routes touches
 * (multi-touch on the Mine screen), plays sounds for explicit player actions
 * only, and plays the English narration of the cinematics.
 */
public final class MainActivity extends Activity {
    static { System.loadLibrary("hash_atlas"); }

    private final Handler handler = new Handler(Looper.getMainLooper());
    private GameView view;
    private SoundPool sfx;
    private int sTap, sBuy, sReward, sClick, sDeny, sEra, sFan, sAsic;
    /** The room tone that is playing: its stream, which loop it is and when it was last checked. */
    private int roomStream, roomKind;
    private float roomVol;
    private long roomAt;
    private boolean fullscreen = true;
    private int orientation = -1;
    private boolean ready, busy, paused, soundOn = true, haptics = true;
    private long pausedAt;
    private String errorText, pendingEvent;
    private MediaPlayer voice;
    private MediaPlayer music;
    private boolean musicPrepared, musicFailed;
    private int musicErrors;
    private float musicVol;
    private long musicAt, musicRetryAt;
    private boolean voicePrepared, voiceDone;
    private float voiceRate = 1.0f;
    private AudioManager audioManager;
    private AudioFocusRequest voiceFocus;
    private boolean focusHeld, focusDucked;
    /** The player pressed Pause on a film: coming back from the background must not undo it. */
    private boolean userPaused;

    private byte[] bytes(String name) throws IOException {
        try (InputStream in = getAssets().open(name); ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            byte[] b = new byte[16384];
            for (int n; (n = in.read(b)) >= 0; ) out.write(b, 0, n);
            return out.toByteArray();
        }
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().setStatusBarColor(0xff0a1019);
        getWindow().setNavigationBarColor(0xff0a1019);
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        view = new GameView();
        setContentView(edgeToEdge(view));
        audioManager = (AudioManager) getSystemService(AUDIO_SERVICE);
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            // Android 13+ predictive back / Android 16 required callback.
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, () -> {
                        if (!gameBack()) moveTaskToBack(true);
                    });
        }
        loadSfx();
        final String lang = Locale.getDefault().getLanguage();
        busy = true;
        new Thread(() -> {
            try {
                String ev = Native.boot(getFilesDir().getAbsolutePath(), lang, bytes("core.wasm"), System.currentTimeMillis());
                if (ev != null && ev.startsWith("error:")) throw new IOException(ev.substring(6));
                handler.post(() -> {
                    ready = true; busy = false; applyFlags();
                    askNotifications();
                    act(ev);
                    view.postInvalidateOnAnimation();
                });
            } catch (Throwable t) {
                android.util.Log.e("SpamToSats", "boot", t);
                handler.post(() -> { errorText = String.valueOf(t.getMessage()); busy = false; view.invalidate(); });
            }
        }, "atlas-boot").start();
    }

    private void loadSfx() {
        sfx = new SoundPool.Builder().setMaxStreams(8).setAudioAttributes(new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build()).build();
        try {
            sTap = load("media/tap.wav"); sBuy = load("media/buy.wav");
            sReward = load("media/reward.wav"); sClick = load("media/click.wav");
            sDeny = load("media/deny.wav"); sEra = load("media/era.wav");
            sFan = loadFirst("media/room_fan.ogg", "media/room_fan.wav");
            sAsic = loadFirst("media/room_asic.ogg", "media/room_asic.wav");
        } catch (IOException e) { android.util.Log.w("SpamToSats", "sfx", e); }
    }
    private int load(String name) throws IOException {
        try (AssetFileDescriptor fd = getAssets().openFd(name)) { return sfx.load(fd, 1); }
    }
    private int loadFirst(String primary, String fallback) throws IOException {
        try { return load(primary); } catch (IOException e) { return load(fallback); }
    }
    private void applyFlags() {
        int f = Native.flags();
        soundOn = (f & 1) != 0;
        haptics = (f & 2) != 0;
        if (view != null) view.setKeepScreenOn((f & 4) != 0);
        if (!soundOn) stopVoice();
        fullscreen = (f & 8) != 0;
        applyFullscreen();
        int voCode = (f >> 6) & 3;
        voiceRate = voCode == 1 ? 1.25f : voCode == 2 ? 1.5f : 1.0f;
        int wantedOrientation = (f >> 4) & 3;
        if (wantedOrientation != orientation) {
            orientation = wantedOrientation;
            setRequestedOrientation(orientation == 1 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
                    : orientation == 2 ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                    : ActivityInfo.SCREEN_ORIENTATION_USER);
            if (view != null) view.layoutViewport();
        }
    }
    /** Hide or show Android's bars; a swipe from the edge brings them back for a moment. */
    private void applyFullscreen() {
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            android.view.WindowInsetsController ic = getWindow().getInsetsController();
            if (ic == null) return;
            int bars = android.view.WindowInsets.Type.systemBars();
            if (fullscreen) {
                ic.setSystemBarsBehavior(android.view.WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                ic.hide(bars);
            } else ic.show(bars);
        } else {
            getWindow().getDecorView().setSystemUiVisibility(fullscreen
                    ? View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    : 0);
        }
    }
    @Override public void onWindowFocusChanged(boolean has) {
        super.onWindowFocusChanged(has);
        if (has) {
            if (!focusHeld) focusDucked = false;
            if (ready) applyFullscreen();
        }
    }
    /**
     * The room tone follows the game: which loop, how loud and how fast come
     * from Native.ambience(), asked ten times a second. Volume glides so nothing clicks.
     */
    private void roomTone(long now) {
        if (sfx == null || now - roomAt < 100) return;
        roomAt = now;
        int a = paused || !ready || busy || focusDucked ? 0 : Native.ambience();
        int kind = a & 0xff;
        float want = ((a >> 8) & 0xff) / 100f, rate = ((a >> 16) & 0xff) / 100f;
        if (kind != roomKind && roomStream != 0) {
            // Another loop (or none): fade this one out first.
            roomVol = Math.max(0f, roomVol - 0.02f);
            if (roomVol <= 0f) { sfx.stop(roomStream); roomStream = 0; roomKind = 0; }
            else sfx.setVolume(roomStream, roomVol, roomVol);
            return;
        }
        if (kind == 0) return;
        if (roomStream == 0) {
            roomVol = 0f;
            // Returns 0 until the sample has finished loading; it is asked again.
            roomStream = sfx.play(kind == 2 ? sAsic : sFan, 0f, 0f, 0, -1, Math.max(0.5f, Math.min(2f, rate)));
            if (roomStream != 0) roomKind = kind;
            return;
        }
        roomVol += Math.max(-0.02f, Math.min(0.02f, want - roomVol));
        sfx.setVolume(roomStream, roomVol, roomVol);
        sfx.setRate(roomStream, Math.max(0.5f, Math.min(2f, rate)));
    }
    private void setMusicSource(MediaPlayer p) throws IOException {
        try (AssetFileDescriptor fd = getAssets().openFd("media/music.m4a")) {
            p.setDataSource(fd.getFileDescriptor(), fd.getStartOffset(), fd.getLength());
        } catch (IOException compressed) {
            // Fallback if an APK/AAB compressed music.m4a: stream once to cache and play from file.
            File cached = new File(getCacheDir(), "music.m4a");
            if (!cached.isFile() || cached.length() == 0) {
                File tmp = new File(getCacheDir(), "music.m4a.tmp");
                try (InputStream in = getAssets().open("media/music.m4a");
                     FileOutputStream out = new FileOutputStream(tmp)) {
                    byte[] b = new byte[16384];
                    for (int n; (n = in.read(b)) >= 0; ) out.write(b, 0, n);
                }
                if (!tmp.renameTo(cached)) cached = tmp;
            }
            try (FileInputStream fis = new FileInputStream(cached)) {
                p.setDataSource(fis.getFD());
            }
        }
    }
    private void failMusic(long now, String detail, Throwable t) {
        if (t != null) android.util.Log.w("SpamToSats", "music " + detail, t);
        else android.util.Log.w("SpamToSats", "music " + detail);
        stopMusic();
        if (++musicErrors >= 5) musicFailed = true;
        else musicRetryAt = now + 3000L;
    }
    /**
     * Background music: one looping track whose volume comes from
     * Native.music(). It fades in and out, and rests while it is silent.
     */
    private void musicTone(long now) {
        float want = paused || !ready || busy || focusDucked ? 0f : Native.music() / 100f;
        if (music == null) {
            if (want <= 0f || musicFailed || now < musicRetryAt) return;
            MediaPlayer p = new MediaPlayer();
            try {
                p.setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build());
                setMusicSource(p);
                p.setLooping(true);
                p.setVolume(0f, 0f);
                p.setOnPreparedListener(m -> { if (music == m) { musicPrepared = true; musicErrors = 0; } });
                p.setOnErrorListener((m, w, x) -> { if (music == m) failMusic(System.currentTimeMillis(), "error " + w + "/" + x, null); return true; });
                music = p; musicPrepared = false; musicVol = 0f;
                p.prepareAsync();
            } catch (Exception e) {
                try { p.release(); } catch (Exception ignored) {}
                music = null;
                failMusic(now, "prepare", e);
            }
            return;
        }
        if (!musicPrepared) return;
        try {
            musicVol += Math.max(-0.02f, Math.min(0.01f, want - musicVol));
            if (musicVol <= 0f) { musicVol = 0f; if (music.isPlaying()) music.pause(); return; }
            music.setVolume(musicVol, musicVol);
            if (!music.isPlaying()) music.start();
        } catch (IllegalStateException e) { failMusic(now, "state", e); }
    }
    private void pauseMusic() {
        musicVol = 0f;
        try { if (music != null && musicPrepared && music.isPlaying()) music.pause(); } catch (IllegalStateException ignored) {}
    }
    private void stopMusic() {
        if (music != null) { try { music.release(); } catch (Exception ignored) {} }
        music = null; musicPrepared = false; musicVol = 0f;
    }
    private void stopRoomTone() {
        if (sfx != null && roomStream != 0) sfx.stop(roomStream);
        roomStream = 0; roomKind = 0; roomVol = 0f;
    }
    private void play(int id, float vol, float jitter) {
        if (soundOn && sfx != null && id != 0) {
            float rate = jitter > 0f ? 1f + (java.util.concurrent.ThreadLocalRandom.current().nextFloat() * 2f - 1f) * jitter : 1f;
            sfx.play(id, vol, vol, 1, 0, Math.max(0.5f, Math.min(2f, rate)));
        }
    }
    private void haptic(int kind) {
        if (haptics && view != null) view.performHapticFeedback(kind);
    }

    /** Events returned by the game. Only player actions make sounds. */
    private void act(String e) {
        if (e == null || e.isEmpty() || e.equals("ok")) return;
        switch (e) {
            case "tap": play(sTap, 0.22f, 0.05f); return;
            case "reward": play(sReward, 0.5f, 0.02f); return;
            case "buy": play(sBuy, 0.35f, 0.03f); haptic(HapticFeedbackConstants.VIRTUAL_KEY); return;
            case "click": play(sClick, 0.25f, 0.04f); return;
            case "deny": play(sDeny, 0.22f, 0.0f); haptic(android.os.Build.VERSION.SDK_INT >= 30 ? HapticFeedbackConstants.REJECT : HapticFeedbackConstants.LONG_PRESS); return;
            case "era": play(sEra, 0.45f, 0.0f); haptic(HapticFeedbackConstants.LONG_PRESS); return;
        }
        if (e.startsWith("sound:")) { applyFlags(); return; }
        if (e.startsWith("vo:")) { voiceCommand(e.substring(3)); return; }
        if (e.startsWith("copy:")) {
            android.content.ClipboardManager cm = (android.content.ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
            if (cm != null) cm.setPrimaryClip(android.content.ClipData.newPlainText("Spam to Sats", e.substring(5)));
            Toast.makeText(this, tr("Copiado", "Copied"), Toast.LENGTH_SHORT).show();
            return;
        }
        if (e.startsWith("url:")) {
            try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(e.substring(4)))); } catch (Exception ignored) {}
            return;
        }
        if (e.startsWith("notify:test:")) {
            String[] p = e.substring(12).split("\n", 2);
            boolean es = "es".equals(Native.uiLang());
            if (android.os.Build.VERSION.SDK_INT >= 33 && checkSelfPermission("android.permission.POST_NOTIFICATIONS") != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                // Ask; if Android no longer shows the question, open the app's notification settings.
                if (shouldShowRequestPermissionRationale("android.permission.POST_NOTIFICATIONS") || !getSharedPreferences("bridge", MODE_PRIVATE).getBoolean("asked_notify", false)) {
                    getSharedPreferences("bridge", MODE_PRIVATE).edit().putBoolean("asked_notify", true).apply();
                    requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 73);
                } else {
                    try {
                        startActivity(new Intent("android.settings.APP_NOTIFICATION_SETTINGS").putExtra("android.provider.extra.APP_PACKAGE", getPackageName()));
                    } catch (Exception ignored) {}
                }
                Toast.makeText(this, tr("Permite las notificaciones y vuelve a probar", "Allow notifications and try again"), Toast.LENGTH_LONG).show();
                return;
            }
            if (p.length == 2) NodeAlert.show(this, p[0], p[1], es);
            return;
        }
        if (e.startsWith("export:")) {
            Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE); i.setType("application/json");
            i.putExtra(Intent.EXTRA_TITLE, "hash-atlas-campaign.json");
            startActivityForResult(i, 72); return;
        }
        if (e.startsWith("import:")) {
            Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE); i.setType("*/*");
            startActivityForResult(i, 71);
        }
    }
    private String tr(String es, String en) { return "es".equals(Native.uiLang()) ? es : en; }

    // ---- Narration ----------------------------------------------------
    private final AudioManager.OnAudioFocusChangeListener focusListener = change -> {
        if (change == AudioManager.AUDIOFOCUS_LOSS || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
            if (change == AudioManager.AUDIOFOCUS_LOSS) {
                if (audioManager != null && voiceFocus != null && focusHeld) {
                    try { audioManager.abandonAudioFocusRequest(voiceFocus); } catch (Exception ignored) {}
                }
                focusHeld = false;
            }
            focusDucked = true;
            if (voice != null && voicePrepared && voice.isPlaying()) voice.pause();
            stopRoomTone();
            pauseMusic();
        } else if (change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK) {
            if (voice != null && voicePrepared) voice.setVolume(0.25f, 0.25f);
        } else if (change == AudioManager.AUDIOFOCUS_GAIN) {
            focusDucked = false;
            if (voice != null && voicePrepared) {
                voice.setVolume(1f, 1f);
                if (!paused && !userPaused && !voiceDone) startVoice(voice);
            }
        }
    };
    private boolean requestVoiceFocus() {
        if (audioManager == null) return true;
        if (focusHeld) return true;
        AudioAttributes attrs = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build();
        voiceFocus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
                .setAudioAttributes(attrs).setAcceptsDelayedFocusGain(false)
                .setOnAudioFocusChangeListener(focusListener, handler).build();
        focusHeld = audioManager.requestAudioFocus(voiceFocus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
        if (focusHeld) focusDucked = false;
        return focusHeld;
    }
    private void abandonVoiceFocus() {
        if (audioManager != null && voiceFocus != null && focusHeld) {
            try { audioManager.abandonAudioFocusRequest(voiceFocus); } catch (Exception ignored) {}
        }
        focusHeld = false;
        focusDucked = false;
    }
    private void applyVoiceRate(MediaPlayer m) {
        if (m == null) return;
        try {
            PlaybackParams pp = m.getPlaybackParams();
            pp.setSpeed(voiceRate);
            m.setPlaybackParams(pp);
        } catch (Exception ignored) {}
    }
    private void startVoice(MediaPlayer m) {
        if (m == null) return;
        applyVoiceRate(m);
        if (!m.isPlaying()) m.start();
    }
    private AssetFileDescriptor openVoiceAsset(String spec) throws IOException {
        if (spec.indexOf('/') < 0) {
            String lang = "es".equals(Native.uiLang()) ? "es" : "en";
            try { return getAssets().openFd("vo/" + lang + "/" + spec + ".ogg"); } catch (IOException ignored) {}
            if (!"en".equals(lang)) {
                try { return getAssets().openFd("vo/en/" + spec + ".ogg"); } catch (IOException ignored) {}
            }
            return getAssets().openFd("vo/" + spec + ".ogg");
        }
        try { return getAssets().openFd("vo/" + spec + ".ogg"); } catch (IOException first) {
            int slash = spec.indexOf('/');
            String id = spec.substring(slash + 1);
            try { return getAssets().openFd("vo/en/" + id + ".ogg"); } catch (IOException second) {
                return getAssets().openFd("vo/" + id + ".ogg");
            }
        }
    }
    private void voiceCommand(String cmd) {
        if (cmd.startsWith("rate:")) {
            try { voiceRate = Math.max(0.75f, Math.min(2.0f, Integer.parseInt(cmd.substring(5)) / 100f)); } catch (Exception ignored) {}
            if (voice != null && voicePrepared && voice.isPlaying()) applyVoiceRate(voice);
            return;
        }
        if (cmd.startsWith("play:")) {
            stopVoice();
            if (!soundOn) return;
            String spec = cmd.substring(5);
            int at = spec.indexOf('@');
            if (at > 0) {
                try { voiceRate = Math.max(0.75f, Math.min(2.0f, Integer.parseInt(spec.substring(at + 1)) / 100f)); } catch (Exception ignored) {}
                spec = spec.substring(0, at);
            }
            if (!requestVoiceFocus()) return;
            try (AssetFileDescriptor fd = openVoiceAsset(spec)) {
                MediaPlayer p = new MediaPlayer();
                voice = p; voicePrepared = false; voiceDone = false; userPaused = false;
                p.setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build());
                p.setDataSource(fd.getFileDescriptor(), fd.getStartOffset(), fd.getLength());
                p.setOnPreparedListener(m -> { if (voice == m) { voicePrepared = true; if (!paused && !userPaused && !focusDucked) startVoice(m); } });
                p.setOnCompletionListener(m -> { if (voice == m) { voiceDone = true; abandonVoiceFocus(); } });
                p.setOnErrorListener((m, w, x) -> { if (voice == m) stopVoice(); return true; });
                p.prepareAsync();
            } catch (Exception ex) {
                android.util.Log.w("SpamToSats", "narration " + spec, ex);
                stopVoice();
            }
        } else if (cmd.startsWith("seek:")) {
            // "seek:<1 = keep playing, 0 = stay paused>:<ms>"
            String[] p = cmd.split(":");
            if (voice != null && voicePrepared && p.length == 3) {
                try {
                    voice.seekTo(Integer.parseInt(p[2]));
                    voiceDone = false;
                    userPaused = !"1".equals(p[1]);
                    if (!userPaused && !paused && requestVoiceFocus()) startVoice(voice);
                } catch (Exception ignored) {}
            }
        } else if (cmd.equals("pause")) {
            userPaused = true;
            if (voice != null && voicePrepared && voice.isPlaying()) voice.pause();
        } else if (cmd.equals("resume")) {
            userPaused = false;
            if (voice != null && voicePrepared && !voiceDone && !paused && requestVoiceFocus()) startVoice(voice);
        } else if (cmd.equals("stop")) {
            stopVoice();
        }
    }
    private void stopVoice() {
        if (voice != null) { try { voice.release(); } catch (Exception ignored) {} }
        voice = null; voicePrepared = false; voiceDone = false; userPaused = false;
        abandonVoiceFocus();
    }
    /** Narration position for the game clock: -1 = none, so the game uses its own clock. */
    private long voicePos() {
        if (voice == null || (focusDucked && !userPaused)) return -1;
        if (!voicePrepared) return 0;
        if (voiceDone) return 1_000_000_000L;
        try { return voice.getCurrentPosition(); } catch (IllegalStateException e) { return -1; }
    }

    /** Ask once for permission to notify, when there is a node that can go down. */
    private void askNotifications() {
        if (!ready || busy || android.os.Build.VERSION.SDK_INT < 33) return;
        if (checkSelfPermission("android.permission.POST_NOTIFICATIONS") == android.content.pm.PackageManager.PERMISSION_GRANTED) return;
        android.content.SharedPreferences sp = getSharedPreferences("bridge", MODE_PRIVATE);
        // Asked once, the first time the game opens.
        if (sp.getBoolean("asked_notify", false)) return;
        sp.edit().putBoolean("asked_notify", true).apply();
        requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 73);
    }

    // ---- Lifecycle ----------------------------------------------------
    @Override protected void onPause() {
        paused = true; pausedAt = System.currentTimeMillis();
        if (ready && !busy) {
            Native.flush(pausedAt);
            NodeAlert.schedule(this, Native.nodeAlert(), "es".equals(Native.uiLang()));
        }
        if (voice != null && voicePrepared && voice.isPlaying()) voice.pause();
        abandonVoiceFocus();
        stopRoomTone();
        pauseMusic();
        super.onPause();
    }
    @Override protected void onResume() {
        super.onResume();
        paused = false;
        if (!focusHeld) focusDucked = false;
        NodeAlert.cancel(this);
        askNotifications();
        if (ready && pausedAt > 0) {
            final long now = System.currentTimeMillis();
            if (now - pausedAt > 20_000) {
                busy = true;
                new Thread(() -> { Native.resume(now); handler.post(() -> { busy = false; view.postInvalidateOnAnimation(); }); }, "atlas-away").start();
            } else {
                Native.resume(now);
            }
        }
        // Only what the system paused is resumed; a film the player paused stays paused.
        if (voice != null && voicePrepared && !voiceDone && !userPaused && requestVoiceFocus()) startVoice(voice);
        pausedAt = 0;
        if (view != null) view.postInvalidateOnAnimation();
    }
    @Override protected void onDestroy() {
        stopVoice();
        stopMusic();
        if (sfx != null) sfx.release();
        handler.removeCallbacksAndMessages(null);
        super.onDestroy();
    }
    @Override public void onBackPressed() {
        if (!gameBack()) super.onBackPressed();
    }
    /** Back inside the game (close a card, go up a page). False: the game has nothing to go back to. */
    private boolean gameBack() {
        if (ready && !busy) {
            String r = Native.back(System.currentTimeMillis());
            if (r != null && !r.isEmpty()) { act(r); view.postInvalidateOnAnimation(); return true; }
        }
        return false;
    }
    /**
     * From Android 15 the window always reaches under the status bar, the
     * navigation bar and any camera cutout. The game is laid out inside them
     * instead, on the bars' colour; the same on every version from Android 11.
     * Hidden bars (full screen) give their space back to the game.
     */
    private View edgeToEdge(View game) {
        android.widget.FrameLayout root = new android.widget.FrameLayout(this);
        root.setBackgroundColor(0xff0a1019);
        root.addView(game, new android.widget.FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            root.setOnApplyWindowInsetsListener((v, in) -> {
                Insets i = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                v.setPadding(i.left, i.top, i.right, i.bottom);
                return WindowInsets.CONSUMED;
            });
        }
        return root;
    }

    /**
     * Write the backup the player asked for. If Android recreated the activity
     * while the file picker was open, the game may still be loading: wait for
     * it instead of writing an empty file. "Saved" is only said after the file
     * has been written and closed without error.
     */
    private void exportTo(final Uri uri, final int tries) {
        if (!ready || busy) {
            if (tries < 60 && errorText == null) { handler.postDelayed(() -> exportTo(uri, tries + 1), 250); return; }
            Toast.makeText(this, tr("No se pudo guardar", "Could not save"), Toast.LENGTH_SHORT).show();
            return;
        }
        boolean ok = false;
        try {
            String json = Native.exportSave(System.currentTimeMillis());
            if (json != null && json.length() > 2 && json.charAt(0) == '{') {
                try (OutputStream out = getContentResolver().openOutputStream(uri)) {
                    if (out == null) throw new IOException("no stream");
                    out.write(json.getBytes(StandardCharsets.UTF_8));
                    out.flush();
                }
                ok = true;
            }
        } catch (Exception ignored) {}
        Toast.makeText(this, ok ? tr("Copia guardada", "Backup saved") : tr("No se pudo guardar", "Could not save"), Toast.LENGTH_SHORT).show();
    }

    @Override protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        if (result != RESULT_OK || data == null || data.getData() == null) return;
        if (code == 72) {
            exportTo(data.getData(), 0);
        } else if (code == 71) {
            try (InputStream in = getContentResolver().openInputStream(data.getData()); ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] b = new byte[8192];
                for (int n; (n = in.read(b)) >= 0; ) { out.write(b, 0, n); if (out.size() > 2_000_000) throw new IOException("too large"); }
                final String raw = new String(out.toByteArray(), StandardCharsets.UTF_8);
                new AlertDialog.Builder(this).setTitle(tr("¿Importar y reemplazar?", "Import and replace?"))
                        .setMessage(tr("La campaña actual se sustituirá.", "Your current campaign will be replaced."))
                        .setNegativeButton(tr("Cancelar", "Cancel"), null)
                        .setPositiveButton(tr("Importar", "Import"), (d, w) -> {
                            // True only once the imported campaign is safely on disk.
                            boolean ok = ready && !busy && Native.importSave(raw, System.currentTimeMillis());
                            Toast.makeText(this, ok ? tr("Partida importada", "Save imported") : tr("No se importó: partida no compatible o no se pudo guardar. Tu campaña sigue igual.", "Not imported: incompatible save or it could not be written. Your campaign is unchanged."), Toast.LENGTH_LONG).show();
                            view.postInvalidateOnAnimation();
                        }).show();
            } catch (Exception e) {
                Toast.makeText(this, tr("No se pudo leer el archivo", "Could not read the file"), Toast.LENGTH_SHORT).show();
            }
        }
    }

    // ---- Drawing and input ----------------------------------------------
    private final class GameView extends View implements DrawList.Painter {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
        private final HashMap<Long, Shader> shaders = new HashMap<>();
        private final Typeface[] fonts = new Typeface[5];
        private final RectF r = new RectF();
        private final Path path = new Path();
        private Canvas c;
        private float scale = 1, offX, offY, logicalW = 390, logicalH = 800;
        private final SparseArray<float[]> pointers = new SparseArray<>();
        private boolean dragging, sliding;
        private float lastY, lastX;
        // A thrown page keeps gliding: speed in logical px per ms, and when it was last applied.
        private float flingV;
        private long flingAt;
        private android.view.VelocityTracker tracker;

        // ---- Screen readers ------------------------------------------------
        // Everything is drawn on this one view, so its buttons are offered to
        // TalkBack as virtual children: each has a name and can be activated.
        private String[] a11yRows = new String[0];
        private int a11yFocus = -1, a11yHover = -1;
        private void loadA11y() {
            String all = ready && !busy ? Native.a11y() : "";
            a11yRows = all == null || all.isEmpty() ? new String[0] : all.split("\n");
        }
        /** Bounds of a control in this view's pixels, or null. Fills label[0]. */
        private Rect a11yBounds(int i, String[] label) {
            if (i < 0 || i >= a11yRows.length) return null;
            String[] p = a11yRows[i].split("\t", 5);
            if (p.length < 5) return null;
            try {
                float x = Float.parseFloat(p[0]), y = Float.parseFloat(p[1]), w = Float.parseFloat(p[2]), h = Float.parseFloat(p[3]);
                if (label != null) label[0] = p[4];
                return new Rect((int) (offX + x * scale), (int) (offY + y * scale), (int) (offX + (x + w) * scale), (int) (offY + (y + h) * scale));
            } catch (NumberFormatException e) { return null; }
        }
        private void a11ySend(int id, int type) {
            AccessibilityManager am = (AccessibilityManager) getSystemService(ACCESSIBILITY_SERVICE);
            String[] label = new String[1];
            if (am == null || !am.isEnabled() || getParent() == null || a11yBounds(id, label) == null) return;
            AccessibilityEvent e = AccessibilityEvent.obtain(type);
            e.setPackageName(getPackageName());
            e.setClassName("android.widget.Button");
            e.setSource(this, id);
            e.getText().add(label[0]);
            getParent().requestSendAccessibilityEvent(this, e);
        }
        private final AccessibilityNodeProvider a11y = new AccessibilityNodeProvider() {
            @Override public AccessibilityNodeInfo createAccessibilityNodeInfo(int id) {
                if (id == View.NO_ID) {
                    AccessibilityNodeInfo n = AccessibilityNodeInfo.obtain(GameView.this);
                    GameView.this.onInitializeAccessibilityNodeInfo(n);
                    loadA11y();
                    for (int i = 0; i < a11yRows.length; i++) n.addChild(GameView.this, i);
                    return n;
                }
                String[] label = new String[1];
                Rect r = a11yBounds(id, label);
                if (r == null) return null;
                AccessibilityNodeInfo n = AccessibilityNodeInfo.obtain(GameView.this, id);
                n.setPackageName(getPackageName());
                n.setClassName("android.widget.Button");
                n.setParent(GameView.this);
                n.setContentDescription(label[0]);
                n.setBoundsInParent(r);
                int[] at = new int[2];
                getLocationOnScreen(at);
                r.offset(at[0], at[1]);
                n.setBoundsInScreen(r);
                n.setVisibleToUser(true); n.setEnabled(true); n.setClickable(true); n.setFocusable(true);
                n.setAccessibilityFocused(a11yFocus == id);
                n.addAction(AccessibilityNodeInfo.ACTION_CLICK);
                n.addAction(a11yFocus == id ? AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS : AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS);
                return n;
            }
            @Override public boolean performAction(int id, int action, Bundle args) {
                if (id == View.NO_ID) return GameView.this.performAccessibilityAction(action, args);
                Rect r = a11yBounds(id, null);
                if (r == null) return false;
                if (action == AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS) {
                    a11yFocus = id; a11ySend(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED); return true;
                }
                if (action == AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS) {
                    a11yFocus = -1; a11ySend(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED); return true;
                }
                if (action == AccessibilityNodeInfo.ACTION_CLICK && ready && !busy) {
                    if (!focusHeld) focusDucked = false;
                    a11ySend(id, AccessibilityEvent.TYPE_VIEW_CLICKED);
                    // The same path as a finger on the middle of the control.
                    act(Native.down((r.exactCenterX() - offX) / scale, (r.exactCenterY() - offY) / scale, System.currentTimeMillis()));
                    applyFlags();
                    a11yFocus = -1;
                    invalidate();
                    sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED);
                    return true;
                }
                return false;
            }
        };
        @Override public AccessibilityNodeProvider getAccessibilityNodeProvider() { return a11y; }
        /** Explore by touch: say the control under the finger. */
        @Override public boolean dispatchHoverEvent(MotionEvent ev) {
            AccessibilityManager am = (AccessibilityManager) getSystemService(ACCESSIBILITY_SERVICE);
            if (am == null || !am.isTouchExplorationEnabled()) return super.dispatchHoverEvent(ev);
            loadA11y();
            int under = -1;
            for (int i = a11yRows.length - 1; i >= 0 && under < 0; i--) {
                Rect r = a11yBounds(i, null);
                if (r != null && r.contains((int) ev.getX(), (int) ev.getY())) under = i;
            }
            if (ev.getActionMasked() == MotionEvent.ACTION_HOVER_EXIT) under = -1;
            if (under != a11yHover) {
                if (a11yHover >= 0) a11ySend(a11yHover, AccessibilityEvent.TYPE_VIEW_HOVER_EXIT);
                a11yHover = under;
                if (under >= 0) a11ySend(under, AccessibilityEvent.TYPE_VIEW_HOVER_ENTER);
            }
            return under >= 0 || super.dispatchHoverEvent(ev);
        }

        GameView() {
            super(MainActivity.this);
            setFocusable(true);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
            setContentDescription("Spam to Sats");
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeJoin(Paint.Join.ROUND);
            String[] names = {"body", "head", "mono", "monobold", "display"};
            Typeface[] fallback = {Typeface.SANS_SERIF, Typeface.create("sans-serif", Typeface.BOLD), Typeface.MONOSPACE,
                    Typeface.create(Typeface.MONOSPACE, Typeface.BOLD), Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)};
            for (int i = 0; i < names.length; i++) {
                try { fonts[i] = Typeface.createFromAsset(getAssets(), "fonts/" + names[i] + ".ttf"); }
                catch (Exception e) { fonts[i] = fallback[i]; }
                if (fonts[i] == null) fonts[i] = fallback[i];
            }
        }
        @Override protected void onSizeChanged(int w, int h, int ow, int oh) {
            layoutViewport();
        }
        private void layoutViewport() {
            int w = getWidth(), h = getHeight();
            if (w <= 0 || h <= 0) return;
            float density = getResources().getDisplayMetrics().density;
            boolean wide = orientation != 1 && w / density >= 600f && w >= h * 1.2f;
            logicalW = wide ? 800f : 390f;
            float maxW = wide ? w : Math.min(w, 520f * density);
            scale = Math.max(0.1f, Math.min(maxW / logicalW, h / (wide ? 430f : 680f)));
            logicalH = Math.min(h / scale, 980f);
            offX = (w - logicalW * scale) / 2f;
            offY = (h - logicalH * scale) / 2f;
            if (ready && (sliding || pointers.size() == 1 && pointers.valueAt(0)[2] == 2))
                act(Native.scrub(0, true, System.currentTimeMillis()));
            pointers.clear();
            dragging = sliding = false;
            flingV = 0;
            invalidate();
        }

        @Override protected void onDraw(Canvas canvas) {
            c = canvas;
            c.drawColor(0xff05070b);
            int base = c.save();
            c.translate(offX, offY);
            c.scale(scale, scale);
            c.clipRect(0, 0, logicalW, logicalH);
            long now = System.currentTimeMillis();
            p.setShader(null);
            roomTone(now);
            if (now - musicAt >= 100) { musicAt = now; musicTone(now); }
            if (ready && !busy) {
                try {
                    if (DrawList.play(Native.frameViewport(logicalW, logicalH, now, voicePos()), this) < 0)
                        android.util.Log.w("SpamToSats", "malformed frame");
                } catch (Throwable t) { android.util.Log.e("SpamToSats", "frame", t); }
            } else {
                p.setStyle(Paint.Style.FILL); p.setColor(0xffffb547);
                p.setTypeface(fonts[4]); p.setTextAlign(Paint.Align.CENTER); p.setTextSize(44);
                c.drawText("SPAM TO SATS", logicalW / 2f, logicalH * 0.42f, p);
                p.setTextSize(13); p.setColor(0xff9caac1); p.setTypeface(fonts[2]);
                boolean es = "es".equals(Locale.getDefault().getLanguage());
                String msg = errorText != null ? (es ? "Error al iniciar: " : "Startup error: ") + errorText
                        : (es ? "Calculando el tiempo transcurrido…" : "Settling time away…");
                c.drawText(msg, logicalW / 2f, logicalH * 0.42f + 34, p);
                c.drawText("....".substring(0, (int) ((now / 300) % 4)), logicalW / 2f, logicalH * 0.42f + 58, p);
            }
            c.restoreToCount(base);
            // The same saved UI interval controls Android and the web.
            if (flingV != 0 && ready && !busy) {
                long t = android.os.SystemClock.uptimeMillis();
                float dt = Math.min(48, t - flingAt);
                flingAt = t;
                Native.drag(flingV * dt);
                // Friction: the glide loses half its speed about every quarter of a second.
                flingV *= (float) Math.exp(-dt / 340.0);
                if (Math.abs(flingV) < 0.03f) flingV = 0;
            }
            if (!paused) postInvalidateDelayed(ready && !busy ? Native.uiInterval() : 33);
        }

        // DrawList.Painter -------------------------------------------------
        private void fill(int color) { p.setShader(null); p.setStyle(Paint.Style.FILL); p.setColor(color); }
        private void stroke(float w, int color) { p.setShader(null); p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(w); p.setColor(color); }
        @Override public void rect(float x, float y, float w, float h, float rad, int color) {
            fill(color); r.set(x, y, x + w, y + h); c.drawRoundRect(r, rad, rad, p);
        }
        @Override public void strokeRect(float x, float y, float w, float h, float rad, float s, int color) {
            stroke(s, color); r.set(x, y, x + w, y + h); c.drawRoundRect(r, rad, rad, p);
        }
        @Override public void line(float x1, float y1, float x2, float y2, float s, int color) {
            stroke(s, color); c.drawLine(x1, y1, x2, y2, p);
        }
        @Override public void ring(float x, float y, float rad, float s, int color) {
            stroke(s, color); c.drawCircle(x, y, rad, p);
        }
        @Override public void dot(float x, float y, float rad, int color) {
            fill(color); c.drawCircle(x, y, rad, p);
        }
        @Override public void arc(float x, float y, float rad, float start, float sweep, float s, int color) {
            stroke(s, color); r.set(x - rad, y - rad, x + rad, y + rad); c.drawArc(r, start, sweep, false, p);
        }
        @Override public void gradient(float x, float y, float w, float h, int top, int bottom) {
            long key = ((long) top << 32) ^ (bottom & 0xffffffffL) ^ ((long) (int) y << 20) ^ ((long) (int) h << 44);
            Shader s = shaders.get(key);
            if (s == null) {
                s = new LinearGradient(0, y, 0, y + h, top, bottom, Shader.TileMode.CLAMP);
                if (shaders.size() < 64) shaders.put(key, s);
            }
            p.setStyle(Paint.Style.FILL); p.setColor(0xffffffff); p.setShader(s);
            c.drawRect(x, y, x + w, y + h, p);
            p.setShader(null);
        }
        @Override public void text(float x, float y, float size, float maxWidth, int style, int color, String t) {
            fill(color);
            int al = DrawList.align(style);
            p.setTextAlign(al == 0 ? Paint.Align.CENTER : al > 0 ? Paint.Align.RIGHT : Paint.Align.LEFT);
            p.setTypeface(fonts[DrawList.font(style)]);
            p.setTextSize(size);
            if (maxWidth > 4) {
                float w = p.measureText(t);
                if (w > maxWidth) p.setTextSize(size * maxWidth / w);
            }
            c.drawText(t, x, y, p);
        }
        @Override public void push(float tx, float ty, float rot, float sc) {
            c.save(); c.translate(tx, ty); if (rot != 0) c.rotate(rot); if (sc != 1) c.scale(sc, sc);
        }
        @Override public void pop() { c.restore(); }
        @Override public void polygon(float[] xy, int n, int color) {
            if (n < 3) return;
            path.rewind(); path.moveTo(xy[0], xy[1]);
            for (int i = 1; i < n; i++) path.lineTo(xy[i * 2], xy[i * 2 + 1]);
            path.close(); fill(color); c.drawPath(path, p);
        }
        @Override public void clip(float x, float y, float w, float h) { c.save(); c.clipRect(x, y, x + w, y + h); }

        @Override public boolean onTouchEvent(MotionEvent ev) {
            if (!ready || busy) return true;
            int action = ev.getActionMasked();
            int idx = ev.getActionIndex();
            int id = ev.getPointerId(idx);
            long now = System.currentTimeMillis();
            if (action == MotionEvent.ACTION_DOWN) {
                if (!focusHeld) focusDucked = false;
                flingV = 0;
                if (tracker != null) tracker.recycle();
                tracker = android.view.VelocityTracker.obtain();
            }
            if (tracker != null) tracker.addMovement(ev);
            switch (action) {
                case MotionEvent.ACTION_DOWN:
                case MotionEvent.ACTION_POINTER_DOWN: {
                    float x = (ev.getX(idx) - offX) / scale, y = (ev.getY(idx) - offY) / scale;
                    if (action == MotionEvent.ACTION_DOWN) { pointers.clear(); dragging = false; sliding = false; lastY = y; lastX = x; }
                    if (action == MotionEvent.ACTION_DOWN && Native.beginSlide(x, y)) {
                        pointers.put(id, new float[]{x, y, 2});
                        invalidate();
                    } else if (Native.immediate()) {
                        // Mine screen: every finger is its own hash attempt.
                        String ev2 = Native.down(x, y, now);
                        if (haptics && ("tap".equals(ev2) || "reward".equals(ev2)))
                            performHapticFeedback("reward".equals(ev2) ? HapticFeedbackConstants.LONG_PRESS : HapticFeedbackConstants.KEYBOARD_TAP);
                        act(ev2);
                        pointers.put(id, new float[]{x, y, 1});
                    } else if (action == MotionEvent.ACTION_DOWN) {
                        pointers.put(id, new float[]{x, y, 0});
                    }
                    break;
                }
                case MotionEvent.ACTION_MOVE: {
                    if (pointers.size() == 1) {
                        int i0 = ev.findPointerIndex(pointers.keyAt(0));
                        float[] st = pointers.valueAt(0);
                        if (i0 >= 0 && st[2] == 2) {
                            float x = (ev.getX(i0) - offX) / scale;
                            act(Native.scrub(x - lastX, false, now));
                            lastX = x;
                            invalidate();
                            break;
                        }
                        if (i0 >= 0 && st[2] == 1) {
                            // Mine screen: a sideways slide moves along the workshop chain.
                            float x = (ev.getX(i0) - offX) / scale, y = (ev.getY(i0) - offY) / scale;
                            if (!sliding && Math.abs(x - st[0]) > 14 && Math.abs(x - st[0]) > 1.5f * Math.abs(y - st[1])) { sliding = true; lastX = x; }
                            if (sliding) { act(Native.scrub(x - lastX, false, now)); lastX = x; invalidate(); }
                        }
                        if (i0 >= 0 && st[2] == 0) {
                            float y = (ev.getY(i0) - offY) / scale;
                            float x = (ev.getX(i0) - offX) / scale;
                            // A sideways slide moves a film back and forth.
                            if (!dragging && !sliding && Math.abs(x - st[0]) > 14 && Math.abs(x - st[0]) > 1.5f * Math.abs(y - st[1])) { sliding = true; lastX = x; }
                            if (sliding) { Native.scrub(x - lastX, false, now); lastX = x; invalidate(); break; }
                            if (!dragging && Math.abs(y - st[1]) > 10) { dragging = true; lastY = y; }
                            if (dragging) { Native.drag(y - lastY); lastY = y; }
                        }
                    }
                    break;
                }
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_POINTER_UP: {
                    float[] st = pointers.get(id);
                    if (sliding || st != null && st[2] == 2) {
                        act(Native.scrub(0, true, now));
                    } else if (st != null && st[2] == 0 && !dragging) {
                        act(Native.down(st[0], st[1], now));
                        applyFlags();
                    }
                    pointers.remove(id);
                    if (action == MotionEvent.ACTION_UP) {
                        if (dragging && tracker != null) {
                            tracker.computeCurrentVelocity(1);
                            float v = tracker.getYVelocity() / scale;
                            if (Math.abs(v) > 0.25f) {
                                flingV = Math.max(-6f, Math.min(6f, v));
                                flingAt = android.os.SystemClock.uptimeMillis();
                                postInvalidateOnAnimation();
                            }
                        }
                        if (tracker != null) { tracker.recycle(); tracker = null; }
                        pointers.clear(); dragging = false; sliding = false;
                    }
                    break;
                }
                case MotionEvent.ACTION_CANCEL:
                    if (sliding || pointers.size() == 1 && pointers.valueAt(0)[2] == 2) act(Native.scrub(0, true, now));
                    if (tracker != null) { tracker.recycle(); tracker = null; }
                    pointers.clear(); dragging = false; sliding = false; break;
            }
            return true;
        }
    }
}
