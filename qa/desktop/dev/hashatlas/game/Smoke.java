package dev.hashatlas.game;

import java.io.File;
import java.nio.file.Files;
import javax.imageio.ImageIO;

/**
 * End-to-end smoke test on a desktop JVM: loads the real Rust library through
 * the same JNI class the app uses, boots a fresh campaign, taps the hash
 * button until two emails are sent and renders frames with the same decoder.
 */
public final class Smoke {
    static int frames;
    static AwtPainter draw(File assets, long now, long vo) throws Exception {
        AwtPainter p = new AwtPainter(assets, 845f, 1f);
        byte[] data = Native.frame(845f, now, vo);
        if (DrawList.play(data, p) < 20) throw new IllegalStateException("bad frame");
        frames++;
        return p;
    }
    public static void main(String[] a) throws Exception {
        System.load(new File(a[0]).getAbsolutePath());
        File assets = new File(a[1]);
        File out = new File(a[2]); out.mkdirs();
        File save = Files.createTempDirectory("atlas-smoke").toFile();
        long now = 1_800_000_000_000L;
        String ev = Native.boot(save.getAbsolutePath(), "es", Files.readAllBytes(new File(assets, "core.wasm").toPath()), now);
        // The chapter card comes first; its left button plays the film.
        if (!ev.isEmpty()) throw new IllegalStateException("boot event: " + ev);
        if (Native.beginSlide(-1, -1)) throw new IllegalStateException("slider captured outside its track");
        draw(assets, now + 100, -1);
        for (float y = 300; y < 760 && !"vo:play:postage".equals(ev); y += 12) ev = Native.down(110, y, now + 200);
        if (!"vo:play:postage".equals(ev)) throw new IllegalStateException("film button not found: " + ev);
        if ((Native.flags() & 3) != 3) throw new IllegalStateException("flags");
        if (!"es".equals(Native.uiLang())) throw new IllegalStateException("lang");
        ImageIO.write(draw(assets, now + 4000, 4000).image, "png", new File(out, "smoke-cinema.png"));
        // Back closes the film; the era card then needs a deferred tap.
        if (Native.back(now + 5000).isEmpty()) throw new IllegalStateException("back not handled");
        draw(assets, now + 5100, -1);
        if (Native.immediate()) throw new IllegalStateException("era card should defer taps");
        // Tap the card's button: find it by scanning the lower part of the card.
        String r = "";
        for (float y = 300; y < 760 && !"click".equals(r); y += 12) r = Native.down(290, y, now + 5200);
        if (!"click".equals(r)) throw new IllegalStateException("era card button not found");
        draw(assets, now + 5300, -1);
        if (!Native.immediate()) throw new IllegalStateException("mine screen should take immediate taps");
        // Find the hash button, then tap until two rewards (two valid stamps).
        float hx = 195, hy = -1;
        for (float y = 500; y < 780; y += 10) { String e = Native.down(hx, y, now + 5400); if ("tap".equals(e) || "reward".equals(e)) { hy = y + 30; break; } }
        if (hy < 0) throw new IllegalStateException("hash button not found");
        int rewards = 0, taps = 0;
        long t = now + 6000;
        while (rewards < 2 && taps < 4000) {
            t += 140; taps++;
            String e = Native.down(hx + (taps % 3 - 1) * 30, hy, t);
            if ("reward".equals(e)) rewards++;
            else if (!"tap".equals(e)) throw new IllegalStateException("unexpected event " + e);
            if (taps % 7 == 0) draw(assets, t + 10, -1);
        }
        if (rewards < 2) throw new IllegalStateException("no stamps after " + taps + " taps");
        ImageIO.write(draw(assets, t + 300, -1).image, "png", new File(out, "smoke-two-emails.png"));
        // Save, export, import round trip and time away.
        Native.flush(t + 1000);
        String json = Native.exportSave(t + 1100);
        if (!json.contains("\"emails_total\":2")) throw new IllegalStateException("export: " + json.substring(0, Math.min(200, json.length())));
        if (!Native.importSave(json, t + 1200)) throw new IllegalStateException("import failed");
        if (Native.importSave("{\"format\":1}", t + 1300)) throw new IllegalStateException("bad import accepted");
        Native.resume(t + 3_600_000);
        draw(assets, t + 3_600_100, -1);
        if (!Native.nodeAlert().isEmpty()) throw new IllegalStateException("no node to alert about in the workshop");
        Native.drag(-40);
        System.out.println("SMOKE OK: taps=" + taps + " frames=" + frames + " save=" + json.length() + " bytes");
    }
}
