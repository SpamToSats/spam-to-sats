package dev.hashatlas.game;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;

/** Decoder for the binary display list produced by the Rust side (src/draw.rs). */
public final class DrawList {
    private DrawList() {}

    /** Drawing backend: an Android Canvas in the app, Java2D in the desktop QA harness. */
    public interface Painter {
        void rect(float x, float y, float w, float h, float r, int color);
        void strokeRect(float x, float y, float w, float h, float r, float stroke, int color);
        void line(float x1, float y1, float x2, float y2, float stroke, int color);
        void ring(float x, float y, float r, float stroke, int color);
        void dot(float x, float y, float r, int color);
        void arc(float x, float y, float r, float start, float sweep, float stroke, int color);
        void gradient(float x, float y, float w, float h, int top, int bottom);
        void text(float x, float y, float size, float maxWidth, int style, int color, String text);
        void push(float tx, float ty, float rotation, float scale);
        void pop();
        void polygon(float[] xy, int points, int color);
        void clip(float x, float y, float w, float h);
    }

    /** Text alignment for a style: -1 left, 0 centre, 1 right. */
    public static int align(int style) {
        switch (style) {
            case 3: case 4: case 6: case 8: case 9: return 0;
            case 5: case 7: case 11: return 1;
            default: return -1;
        }
    }
    /** Font slot for a style: 0 body, 1 heading, 2 mono, 3 mono bold, 4 display. */
    public static int font(int style) {
        switch (style) {
            case 0: case 6: return 0;
            case 1: case 3: case 5: return 1;
            case 2: case 4: case 7: return 2;
            case 8: return 3;
            default: return 4;
        }
    }

    private static final float[] POLY = new float[512];

    /** Replays a frame. Returns the number of operations, or -1 if the data is malformed. */
    public static int play(byte[] data, Painter p) {
        if (data == null) return -1;
        ByteBuffer b = ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN);
        int ops = 0, depth = 0;
        try {
            while (b.hasRemaining()) {
                int op = b.get() & 0xff;
                ops++;
                switch (op) {
                    case 1: p.rect(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 2: p.strokeRect(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 3: p.line(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 4: p.ring(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 5: p.dot(b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 6: p.arc(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt()); break;
                    case 7: p.gradient(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat(), b.getInt(), b.getInt()); break;
                    case 8: {
                        float x = b.getFloat(), y = b.getFloat(), size = b.getFloat(), maxw = b.getFloat();
                        int style = b.get() & 0xff, color = b.getInt(), len = b.getShort() & 0xffff;
                        String t = new String(data, b.position(), len, StandardCharsets.UTF_8);
                        b.position(b.position() + len);
                        p.text(x, y, size, maxw, style, color, t);
                        break;
                    }
                    case 9: p.push(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat()); depth++; break;
                    case 10: if (depth > 0) { p.pop(); depth--; } break;
                    case 11: {
                        int n = b.get() & 0xff;
                        for (int i = 0; i < n * 2; i++) POLY[i] = b.getFloat();
                        p.polygon(POLY, n, b.getInt());
                        break;
                    }
                    case 12: p.clip(b.getFloat(), b.getFloat(), b.getFloat(), b.getFloat()); depth++; break;
                    default: return -1;
                }
            }
        } catch (RuntimeException e) {
            ops = -1;
        }
        while (depth-- > 0) p.pop();
        return ops;
    }
}
