package dev.hashatlas.game;

/** JNI surface of the Rust game library. Pure Java so it also loads on a desktop JVM for QA. */
public final class Native {
    private Native() {}
    public static native String boot(String path, String lang, byte[] wasm, long now);
    /** Binary display list for one frame (see src/draw.rs). */
    public static native byte[] frame(float height, long now, long voMs);
    /** Responsive frame; 390-unit portrait or 800-unit wide layout. */
    public static native byte[] frameViewport(float width, float height, long now, long voMs);
    public static native String down(float x, float y, long now);
    /** Capture a slider under the pointer before interpreting movement as scrolling. */
    public static native boolean beginSlide(float x, float y);
    public static native void drag(float dy);
    /** Horizontal slide over a film; returns "vo:seek:<play>:<ms>" when the finger lifts. */
    public static native String scrub(float dx, boolean done, long now);
    public static native boolean immediate();
    /** Preferred interval between interface frames, in milliseconds. */
    public static native int uiInterval();
    public static native void flush(long now);
    public static native void resume(long now);
    public static native String back(long now);
    public static native boolean importSave(String json, long now);
    public static native String exportSave(long now);
    public static native String uiLang();
    /** Room tone: kind | volume % << 8 | rate % << 16; 0 is silence. */
    public static native int ambience();
    public static native int music();
    /** 1 sound, 2 haptics, 4 keep the screen awake, 8 full screen; bits 4–5: auto/portrait/landscape. */
    public static native int flags();
    /** Named controls on screen, one per line: x, y, w, h and label separated by tabs. */
    public static native String a11y();
    /** "seconds\ntitle\ntext" for the node-down notification; empty when none is due. */
    public static native String nodeAlert();
}
