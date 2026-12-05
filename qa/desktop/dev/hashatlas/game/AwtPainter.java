package dev.hashatlas.game;

import java.awt.*;
import java.awt.geom.*;
import java.awt.image.BufferedImage;
import java.io.File;
import java.util.ArrayDeque;

/** Java2D backend for the display list: the desktop stand-in for the Android Canvas. */
public final class AwtPainter implements DrawList.Painter {
    public final BufferedImage image;
    private final Graphics2D g;
    private final ArrayDeque<Object[]> stack = new ArrayDeque<>();
    private final Font[] fonts = new Font[5];
    private final Font fallback = new Font("DejaVu Sans", Font.PLAIN, 12);
    public int texts, shrunk;

    public AwtPainter(File assets, float logicalHeight, float scale) throws Exception {
        image = new BufferedImage(Math.round(390 * scale), Math.round(logicalHeight * scale), BufferedImage.TYPE_INT_ARGB);
        g = image.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        g.setRenderingHint(RenderingHints.KEY_FRACTIONALMETRICS, RenderingHints.VALUE_FRACTIONALMETRICS_ON);
        g.setRenderingHint(RenderingHints.KEY_STROKE_CONTROL, RenderingHints.VALUE_STROKE_PURE);
        g.setColor(new Color(0x05070b));
        g.fillRect(0, 0, image.getWidth(), image.getHeight());
        g.scale(scale, scale);
        g.clipRect(0, 0, 390, Math.round(logicalHeight));
        String[] names = {"body", "head", "mono", "monobold", "display"};
        for (int i = 0; i < names.length; i++)
            fonts[i] = Font.createFont(Font.TRUETYPE_FONT, new File(assets, "fonts/" + names[i] + ".ttf"));
    }
    private static Color col(int argb) { return new Color(argb, true); }
    private void stroke(float w) { g.setStroke(new BasicStroke(w, BasicStroke.CAP_ROUND, BasicStroke.JOIN_ROUND)); }

    @Override public void rect(float x, float y, float w, float h, float r, int c) {
        g.setColor(col(c)); g.fill(new RoundRectangle2D.Float(x, y, w, h, Math.min(r * 2, w), Math.min(r * 2, h)));
    }
    @Override public void strokeRect(float x, float y, float w, float h, float r, float s, int c) {
        g.setColor(col(c)); stroke(s); g.draw(new RoundRectangle2D.Float(x, y, w, h, Math.min(r * 2, w), Math.min(r * 2, h)));
    }
    @Override public void line(float x1, float y1, float x2, float y2, float s, int c) {
        g.setColor(col(c)); stroke(s); g.draw(new Line2D.Float(x1, y1, x2, y2));
    }
    @Override public void ring(float x, float y, float r, float s, int c) {
        g.setColor(col(c)); stroke(s); g.draw(new Ellipse2D.Float(x - r, y - r, r * 2, r * 2));
    }
    @Override public void dot(float x, float y, float r, int c) {
        g.setColor(col(c)); g.fill(new Ellipse2D.Float(x - r, y - r, r * 2, r * 2));
    }
    @Override public void arc(float x, float y, float r, float start, float sweep, float s, int c) {
        // Android angles run clockwise from 3 o'clock; Java2D runs counter-clockwise.
        g.setColor(col(c)); stroke(s); g.draw(new Arc2D.Float(x - r, y - r, r * 2, r * 2, -start, -sweep, Arc2D.OPEN));
    }
    @Override public void gradient(float x, float y, float w, float h, int top, int bottom) {
        g.setPaint(new GradientPaint(0, y, col(top), 0, y + h, col(bottom)));
        g.fill(new Rectangle2D.Float(x, y, w, h));
    }
    @Override public void text(float x, float y, float size, float maxWidth, int style, int c, String t) {
        texts++;
        Font f = fonts[DrawList.font(style)].deriveFont(size);
        float w = width(f, t);
        if (maxWidth > 4 && w > maxWidth) { f = f.deriveFont(size * maxWidth / w); w = width(f, t); shrunk++; }
        int al = DrawList.align(style);
        float sx = al == 0 ? x - w / 2 : al > 0 ? x - w : x;
        g.setColor(col(c));
        // Physical fonts have no automatic fallback in Java2D; emulate Android's.
        int i = 0;
        while (i < t.length()) {
            boolean ok = f.canDisplay(t.codePointAt(i));
            int j = i;
            while (j < t.length() && f.canDisplay(t.codePointAt(j)) == ok) j += Character.charCount(t.codePointAt(j));
            Font use = ok ? f : fallback.deriveFont(f.getSize2D());
            String run = t.substring(i, j);
            g.setFont(use); g.drawString(run, sx, y);
            sx += (float) use.getStringBounds(run, g.getFontRenderContext()).getWidth();
            i = j;
        }
    }
    private float width(Font f, String t) {
        float w = 0; int i = 0;
        while (i < t.length()) {
            boolean ok = f.canDisplay(t.codePointAt(i));
            int j = i;
            while (j < t.length() && f.canDisplay(t.codePointAt(j)) == ok) j += Character.charCount(t.codePointAt(j));
            Font use = ok ? f : fallback.deriveFont(f.getSize2D());
            w += (float) use.getStringBounds(t.substring(i, j), g.getFontRenderContext()).getWidth();
            i = j;
        }
        return w;
    }
    @Override public void push(float tx, float ty, float rot, float sc) {
        stack.push(new Object[]{g.getTransform(), g.getClip()});
        g.translate(tx, ty); g.rotate(Math.toRadians(rot)); g.scale(sc, sc);
    }
    @Override public void pop() {
        Object[] s = stack.pop(); g.setTransform((AffineTransform) s[0]); g.setClip((Shape) s[1]);
    }
    @Override public void polygon(float[] xy, int n, int c) {
        if (n < 3) return;
        Path2D.Float p = new Path2D.Float(); p.moveTo(xy[0], xy[1]);
        for (int i = 1; i < n; i++) p.lineTo(xy[i * 2], xy[i * 2 + 1]);
        p.closePath(); g.setColor(col(c)); g.fill(p);
    }
    @Override public void clip(float x, float y, float w, float h) {
        stack.push(new Object[]{g.getTransform(), g.getClip()});
        g.clip(new Rectangle2D.Float(x, y, w, h));
    }
}
