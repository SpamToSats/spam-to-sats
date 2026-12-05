package dev.hashatlas.game;

import java.awt.image.BufferedImage;
import java.awt.image.DataBufferInt;
import java.io.BufferedOutputStream;
import java.io.DataInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.OutputStream;

/** Renders a film's display lists (*.frames) as raw BGRA frames on stdout, for ffmpeg. */
public final class FilmRender {
    public static void main(String[] a) throws Exception {
        File assets = new File(a[0]);
        float scale = Float.parseFloat(a[2]);
        OutputStream out = new BufferedOutputStream(System.out, 1 << 22);
        try (DataInputStream in = new DataInputStream(new java.io.BufferedInputStream(new FileInputStream(a[1]), 1 << 20))) {
            byte[] len = new byte[4];
            byte[] row = null;
            while (in.read(len) == 4) {
                int n = (len[0] & 255) | (len[1] & 255) << 8 | (len[2] & 255) << 16 | (len[3] & 255) << 24;
                byte[] frame = new byte[n];
                in.readFully(frame);
                AwtPainter p = new AwtPainter(assets, 845f, scale);
                if (DrawList.play(frame, p) < 0) throw new IllegalStateException("malformed frame");
                BufferedImage img = p.image;
                int[] px = ((DataBufferInt) img.getRaster().getDataBuffer()).getData();
                if (row == null) row = new byte[px.length * 4];
                for (int i = 0, j = 0; i < px.length; i++) {
                    int v = px[i];
                    row[j++] = (byte) v; row[j++] = (byte) (v >> 8); row[j++] = (byte) (v >> 16); row[j++] = (byte) 255;
                }
                out.write(row);
            }
        }
        out.flush();
    }
}
