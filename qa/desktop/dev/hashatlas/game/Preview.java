package dev.hashatlas.game;

import java.io.File;
import java.nio.file.Files;
import javax.imageio.ImageIO;

/** Renders display-list dumps (*.bin from `cargo run --example preview`) to PNG. */
public final class Preview {
    public static void main(String[] a) throws Exception {
        File assets = new File(a[0]);
        File dir = new File(a[1]);
        float h = a.length > 2 ? Float.parseFloat(a[2]) : 845f;
        File[] files = dir.listFiles((d, n) -> n.endsWith(".bin"));
        java.util.Arrays.sort(files);
        for (File f : files) {
            AwtPainter p = new AwtPainter(assets, h, 2f);
            int ops = DrawList.play(Files.readAllBytes(f.toPath()), p);
            if (ops < 0) throw new IllegalStateException("malformed frame " + f);
            File out = new File(dir, f.getName().replace(".bin", ".png"));
            ImageIO.write(p.image, "png", out);
            System.out.println(out.getName() + "  ops=" + ops + " texts=" + p.texts + " shrunk=" + p.shrunk);
        }
    }
}
