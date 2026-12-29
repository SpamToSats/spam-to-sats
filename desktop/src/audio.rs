use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::common::Tier;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::{Hint, Probe};
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia_opus::OpusDecoder;

pub const OUT_RATE: u32 = 48_000;

#[derive(Clone)]
pub struct SampleClip {
    /// Interleaved f32 samples resampled to `OUT_RATE` (48 kHz).
    pub data: Arc<Vec<f32>>,
    pub channels: u8,
}

impl SampleClip {
    pub fn frames(&self) -> usize {
        self.data.len() / (self.channels.max(1) as usize)
    }

    #[inline]
    fn sample_stereo(&self, frame_idx: usize) -> (f32, f32) {
        if self.channels == 1 {
            let s = self.data[frame_idx];
            (s, s)
        } else {
            let i = frame_idx * 2;
            (self.data[i], self.data[i + 1])
        }
    }

    #[inline]
    fn sample_interp(&self, pos: f64) -> Option<(f32, f32)> {
        let total = self.frames();
        if total == 0 || pos < 0.0 {
            return None;
        }
        let i0 = pos as usize;
        if i0 >= total {
            return None;
        }
        let frac = (pos - i0 as f64) as f32;
        let (l0, r0) = self.sample_stereo(i0);
        let i1 = (i0 + 1).min(total - 1);
        let (l1, r1) = self.sample_stereo(i1);
        Some((l0 + (l1 - l0) * frac, r0 + (r1 - r0) * frac))
    }
}

pub fn decode_audio(bytes: &'static [u8], ext: &str, want_stereo: bool) -> Result<SampleClip, String> {
    let mut probe = Probe::new();
    symphonia::default::register_enabled_formats(&mut probe);

    let mut registry = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut registry);
    registry.register_audio_decoder_at_tier::<OpusDecoder>(Tier::Fallback);

    let mut hint = Hint::new();
    if !ext.is_empty() {
        hint.with_extension(ext);
    }

    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), MediaSourceStreamOptions::default());
    let mut format = probe
        .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
        .map_err(|e| format!("probe {ext}: {e}"))?;

    let track = format
        .default_track(TrackType::Audio)
        .or_else(|| format.tracks().iter().find(|t| t.codec_params.as_ref().is_some_and(|p| p.is_audio())))
        .ok_or_else(|| format!("no audio track in {ext}"))?;

    let track_id = track.id;
    let audio_params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| format!("missing audio params in {ext}"))?
        .clone();

    let mut src_rate = audio_params.sample_rate.unwrap_or(OUT_RATE);
    let mut decoder = registry
        .make_audio_decoder(&audio_params, &AudioDecoderOptions::default())
        .map_err(|e| format!("decoder {ext}: {e}"))?;

    let out_ch: usize = if want_stereo { 2 } else { 1 };
    let mut raw: Vec<f32> = Vec::new();
    let mut packet_buf: Vec<f32> = Vec::new();

    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(format!("packet {ext}: {e}")),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                src_rate = decoded.spec().rate();
                let ch = decoded.spec().channels().count().max(1);
                let frames = decoded.frames();
                if frames == 0 {
                    continue;
                }
                packet_buf.clear();
                decoded.copy_to_vec_interleaved::<f32>(&mut packet_buf);
                if out_ch == 1 {
                    if ch == 1 {
                        raw.extend_from_slice(&packet_buf[..frames.min(packet_buf.len())]);
                    } else {
                        for f in 0..frames {
                            let base = f * ch;
                            if base + 1 < packet_buf.len() {
                                raw.push((packet_buf[base] + packet_buf[base + 1]) * 0.5);
                            } else if base < packet_buf.len() {
                                raw.push(packet_buf[base]);
                            }
                        }
                    }
                } else if ch == 1 {
                    for &s in &packet_buf[..frames.min(packet_buf.len())] {
                        raw.push(s);
                        raw.push(s);
                    }
                } else if ch == 2 {
                    let take = (frames * 2).min(packet_buf.len());
                    raw.extend_from_slice(&packet_buf[..take]);
                } else {
                    for f in 0..frames {
                        let base = f * ch;
                        if base + 1 < packet_buf.len() {
                            raw.push(packet_buf[base]);
                            raw.push(packet_buf[base + 1]);
                        }
                    }
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(format!("decode {ext}: {e}")),
        }
    }

    if src_rate == 0 || src_rate == OUT_RATE || raw.is_empty() {
        return Ok(SampleClip {
            data: Arc::new(raw),
            channels: out_ch as u8,
        });
    }

    let in_frames = raw.len() / out_ch;
    let out_frames = ((in_frames as u64 * OUT_RATE as u64) / src_rate as u64).max(1) as usize;
    let step = src_rate as f64 / OUT_RATE as f64;
    let mut resampled = Vec::with_capacity(out_frames * out_ch);
    for i in 0..out_frames {
        let p = i as f64 * step;
        let i0 = (p as usize).min(in_frames - 1);
        let i1 = (i0 + 1).min(in_frames - 1);
        let frac = (p - i0 as f64) as f32;
        for c in 0..out_ch {
            let s0 = raw[i0 * out_ch + c];
            let s1 = raw[i1 * out_ch + c];
            resampled.push(s0 + (s1 - s0) * frac);
        }
    }
    Ok(SampleClip {
        data: Arc::new(resampled),
        channels: out_ch as u8,
    })
}

struct ActiveOneShot {
    clip: SampleClip,
    pos: f64,
    rate: f64,
    vol: f32,
}

struct MixerInner {
    sound_on: bool,
    window_paused: bool,
    sfx_bank: HashMap<&'static str, SampleClip>,
    active_sfx: Vec<ActiveOneShot>,

    room_fan: Option<SampleClip>,
    room_asic: Option<SampleClip>,
    room_kind: u8,
    room_want_kind: u8,
    room_pos: f64,
    room_vol: f32,
    room_want_vol: f32,
    room_rate: f64,

    music_clip: Option<SampleClip>,
    music_loading: bool,
    music_failed: bool,
    music_pos: usize,
    music_vol: f32,
    music_want_vol: f32,

    voice_clip: Option<SampleClip>,
    voice_pos: f64,
    voice_rate: f64,
    voice_user_paused: bool,
    voice_done: bool,
    rng_state: u64,
}

impl MixerInner {
    fn rand_unit(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let bits = (self.rng_state >> 40) as u32;
        (bits as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0
    }

    fn mix_into(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let muted = !self.sound_on || self.window_paused;

        // Smooth volume glides (~10 Hz steps on Android/Web; per-chunk at 50 Hz here, so 1/5 step).
        if self.room_want_kind != self.room_kind && self.room_kind != 0 {
            self.room_vol = (self.room_vol - 0.006).max(0.0);
            if self.room_vol <= 0.0 {
                self.room_kind = self.room_want_kind;
                self.room_pos = 0.0;
            }
        } else {
            self.room_kind = self.room_want_kind;
            let target = if muted || self.room_kind == 0 { 0.0 } else { self.room_want_vol };
            let diff = target - self.room_vol;
            self.room_vol = (self.room_vol + diff.clamp(-0.005, 0.005)).clamp(0.0, 1.0);
        }

        let music_target = if muted || self.music_clip.is_none() { 0.0 } else { self.music_want_vol };
        let mdiff = music_target - self.music_vol;
        self.music_vol = (self.music_vol + mdiff.clamp(-0.005, 0.0025)).clamp(0.0, 1.0);

        for f in 0..frames {
            let mut l = 0.0f32;
            let mut r = 0.0f32;

            // 1. One-shot SFX
            let mut i = 0;
            while i < self.active_sfx.len() {
                let s = &mut self.active_sfx[i];
                if let Some((sl, sr)) = s.clip.sample_interp(s.pos) {
                    if !muted {
                        l += sl * s.vol;
                        r += sr * s.vol;
                    }
                    s.pos += s.rate;
                    i += 1;
                } else {
                    self.active_sfx.swap_remove(i);
                }
            }

            // 2. Room tone loop
            if self.room_kind != 0 && self.room_vol > 0.0001 {
                let clip_opt = if self.room_kind == 2 {
                    self.room_asic.as_ref()
                } else {
                    self.room_fan.as_ref()
                };
                if let Some(clip) = clip_opt {
                    let total = clip.frames();
                    if total > 0 {
                        while self.room_pos >= total as f64 {
                            self.room_pos -= total as f64;
                        }
                        if let Some((rl, rr)) = clip.sample_interp(self.room_pos) {
                            l += rl * self.room_vol;
                            r += rr * self.room_vol;
                        }
                        self.room_pos += self.room_rate;
                    }
                }
            }

            // 3. Background music loop
            if self.music_vol > 0.0001 {
                if let Some(clip) = self.music_clip.as_ref() {
                    let total = clip.frames();
                    if total > 0 {
                        if self.music_pos >= total {
                            self.music_pos %= total;
                        }
                        let (ml, mr) = clip.sample_stereo(self.music_pos);
                        l += ml * self.music_vol;
                        r += mr * self.music_vol;
                        self.music_pos += 1;
                    }
                }
            }

            // 4. Voice narration
            if !self.window_paused && !self.voice_user_paused && !self.voice_done {
                if let Some(clip) = self.voice_clip.as_ref() {
                    if let Some((vl, vr)) = clip.sample_interp(self.voice_pos) {
                        if self.sound_on {
                            l += vl * 0.92;
                            r += vr * 0.92;
                        }
                        self.voice_pos += self.voice_rate;
                    } else {
                        self.voice_done = true;
                    }
                }
            }

            out[f * 2] = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
            out[f * 2 + 1] = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
    }
}

#[derive(Clone)]
pub struct AudioEngine {
    inner: Arc<Mutex<MixerInner>>,
    voice_cache: Arc<Mutex<HashMap<String, SampleClip>>>,
}

impl AudioEngine {
    pub fn start(
        sfx_sources: &[(&'static str, &'static [u8])],
        room_fan_ogg: &'static [u8],
        room_asic_ogg: &'static [u8],
    ) -> Self {
        let mut sfx_bank = HashMap::new();
        for &(name, bytes) in sfx_sources {
            if let Ok(clip) = decode_audio(bytes, "wav", false) {
                sfx_bank.insert(name, clip);
            }
        }
        let room_fan = decode_audio(room_fan_ogg, "ogg", false).ok();
        let room_asic = decode_audio(room_asic_ogg, "ogg", false).ok();

        let inner = Arc::new(Mutex::new(MixerInner {
            sound_on: true,
            window_paused: false,
            sfx_bank,
            active_sfx: Vec::with_capacity(16),
            room_fan,
            room_asic,
            room_kind: 0,
            room_want_kind: 0,
            room_pos: 0.0,
            room_vol: 0.0,
            room_want_vol: 0.0,
            room_rate: 1.0,
            music_clip: None,
            music_loading: false,
            music_failed: false,
            music_pos: 0,
            music_vol: 0.0,
            music_want_vol: 0.0,
            voice_clip: None,
            voice_pos: 0.0,
            voice_rate: 1.0,
            voice_user_paused: false,
            voice_done: false,
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }));

        let mixer_for_thread = Arc::clone(&inner);
        thread::Builder::new()
            .name("atlas-audio".into())
            .spawn(move || run_audio_thread(mixer_for_thread))
            .ok();

        Self {
            inner,
            voice_cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn set_flags(&self, sound_on: bool, vo_rate: f64) {
        let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !sound_on && m.sound_on {
            m.voice_clip = None;
            m.voice_done = false;
        }
        m.sound_on = sound_on;
        m.voice_rate = vo_rate.clamp(0.75, 2.0);
    }

    pub fn set_window_paused(&self, paused: bool) {
        let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        m.window_paused = paused;
        if paused {
            m.music_vol = 0.0;
        }
    }

    pub fn play_sfx(&self, name: &str) {
        let (vol, jitter) = match name {
            "tap" => (0.22, 0.05),
            "reward" => (0.50, 0.02),
            "buy" => (0.35, 0.03),
            "click" => (0.25, 0.04),
            "deny" => (0.22, 0.00),
            "era" => (0.45, 0.00),
            _ => return,
        };
        let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !m.sound_on || m.window_paused {
            return;
        }
        let rate = if jitter > 0.0 {
            (1.0 + (m.rand_unit() * jitter) as f64).clamp(0.5, 2.0)
        } else {
            1.0
        };
        if let Some(clip) = m.sfx_bank.get(name).cloned() {
            if m.active_sfx.len() >= 12 {
                m.active_sfx.remove(0);
            }
            m.active_sfx.push(ActiveOneShot { clip, pos: 0.0, rate, vol });
        }
    }

    pub fn update_ambience(&self, packed: i32, music_pct: i32, music_bytes: &'static [u8]) {
        let kind = (packed & 0xff) as u8;
        let want_vol = ((packed >> 8) & 0xff) as f32 / 100.0;
        let rate = (((packed >> 16) & 0xff) as f64 / 100.0).clamp(0.5, 2.0);
        let want_music = (music_pct.max(0) as f32 / 100.0).clamp(0.0, 1.0);

        let should_decode_music = {
            let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            m.room_want_kind = kind;
            m.room_want_vol = want_vol;
            if kind != 0 {
                m.room_rate = rate;
            }
            m.music_want_vol = want_music;
            if want_music > 0.0 && m.music_clip.is_none() && !m.music_loading && !m.music_failed {
                m.music_loading = true;
                true
            } else {
                false
            }
        };

        if should_decode_music {
            let inner = Arc::clone(&self.inner);
            thread::spawn(move || {
                let res = decode_audio(music_bytes, "m4a", true);
                let mut m = inner.lock().unwrap_or_else(|e| e.into_inner());
                m.music_loading = false;
                match res {
                    Ok(clip) => m.music_clip = Some(clip),
                    Err(_) => m.music_failed = true,
                }
            });
        }
    }

    pub fn voice_cmd(&self, cmd: &str, ui_lang: &str, lookup: fn(&str) -> Option<&'static [u8]>) {
        if let Some(rest) = cmd.strip_prefix("rate:") {
            if let Ok(pct) = rest.parse::<f64>() {
                let r = pct / 100.0;
                if (0.75..=2.0).contains(&r) {
                    let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    m.voice_rate = r;
                }
            }
            return;
        }
        if let Some(rest) = cmd.strip_prefix("play:") {
            let (sound_on, mut rate) = {
                let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                m.voice_clip = None;
                m.voice_done = false;
                m.voice_user_paused = false;
                (m.sound_on, m.voice_rate)
            };
            if !sound_on {
                return;
            }
            let mut spec = rest.to_string();
            if let Some(at) = spec.find('@') {
                if let Ok(pct) = spec[at + 1..].parse::<f64>() {
                    let r2 = pct / 100.0;
                    if (0.75..=2.0).contains(&r2) {
                        rate = r2;
                    }
                }
                spec.truncate(at);
            }
            if !spec.contains('/') {
                let prefix = if ui_lang == "es" { "es/" } else { "en/" };
                spec = format!("{prefix}{spec}");
            }
            let clip = self.load_voice(&spec, lookup).or_else(|| {
                if let Some((_, id)) = spec.split_once('/') {
                    let alt = if spec.starts_with("en/") {
                        id.to_string()
                    } else {
                        format!("en/{id}")
                    };
                    self.load_voice(&alt, lookup)
                } else {
                    None
                }
            });
            if let Some(clip) = clip {
                let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                m.voice_rate = rate;
                m.voice_pos = 0.0;
                m.voice_done = false;
                m.voice_user_paused = false;
                m.voice_clip = Some(clip);
            }
        } else if let Some(rest) = cmd.strip_prefix("seek:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() == 2 {
                if let Ok(ms) = parts[1].parse::<f64>() {
                    let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    if m.voice_clip.is_some() {
                        m.voice_pos = (ms.max(0.0) / 1000.0) * OUT_RATE as f64;
                        m.voice_done = false;
                        m.voice_user_paused = parts[0] != "1";
                    }
                }
            }
        } else if cmd == "pause" {
            let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            m.voice_user_paused = true;
        } else if cmd == "resume" {
            let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            m.voice_user_paused = false;
        } else if cmd == "stop" {
            let mut m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            m.voice_clip = None;
            m.voice_done = false;
        }
    }

    fn load_voice(&self, key: &str, lookup: fn(&str) -> Option<&'static [u8]>) -> Option<SampleClip> {
        {
            let cache = self.voice_cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(c) = cache.get(key) {
                return Some(c.clone());
            }
        }
        let bytes = lookup(key)?;
        let clip = decode_audio(bytes, "ogg", false).ok()?;
        let mut cache = self.voice_cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() > 24 {
            cache.clear();
        }
        cache.insert(key.to_string(), clip.clone());
        Some(clip)
    }

    pub fn voice_pos_ms(&self) -> i64 {
        let m = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if m.voice_clip.is_none() {
            return -1;
        }
        if m.voice_done {
            return 1_000_000_000;
        }
        ((m.voice_pos / OUT_RATE as f64) * 1000.0).round() as i64
    }
}

fn try_platform_audio(mixer: &Arc<Mutex<MixerInner>>) -> bool {
    #[cfg(target_os = "linux")]
    {
        if linux_audio::try_pulse(mixer) || linux_audio::try_alsa(mixer) {
            return true;
        }
    }
    #[cfg(target_os = "windows")]
    {
        if win_audio::try_winmm(mixer) {
            return true;
        }
    }
    false
}

fn run_audio_thread(mixer: Arc<Mutex<MixerInner>>) {
    let mut buf = vec![0i16; 960 * 2];
    let step = Duration::from_millis(20);
    loop {
        let _ = try_platform_audio(&mixer);
        // Silent fallback clock (~2 s before retrying device reconnection) so narration
        // positions still advance at real-time speed while no audio device is available.
        let mut next = Instant::now() + step;
        for _ in 0..100 {
            {
                let mut m = mixer.lock().unwrap_or_else(|e| e.into_inner());
                m.mix_into(&mut buf);
            }
            let now = Instant::now();
            if next > now {
                thread::sleep(next - now);
            } else {
                next = now;
            }
            next += step;
        }
    }
}

#[cfg(target_os = "linux")]
mod linux_audio {
    use super::{MixerInner, OUT_RATE};
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::ptr;
    use std::sync::{Arc, Mutex};

    #[link(name = "dl")]
    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    const RTLD_NOW: c_int = 2;

    #[repr(C)]
    struct PaSampleSpec {
        format: c_int,
        rate: u32,
        channels: u8,
    }

    #[repr(C)]
    struct PaBufferAttr {
        maxlength: u32,
        tlength: u32,
        prebuf: u32,
        minreq: u32,
        fragsize: u32,
    }

    pub fn try_pulse(mixer: &Arc<Mutex<MixerInner>>) -> bool {
        unsafe {
            let lib = dlopen(b"libpulse-simple.so.0\0".as_ptr() as *const c_char, RTLD_NOW);
            if lib.is_null() {
                return false;
            }
            let p_new = dlsym(lib, b"pa_simple_new\0".as_ptr() as *const c_char);
            let p_write = dlsym(lib, b"pa_simple_write\0".as_ptr() as *const c_char);
            let p_free = dlsym(lib, b"pa_simple_free\0".as_ptr() as *const c_char);
            if p_new.is_null() || p_write.is_null() || p_free.is_null() {
                return false;
            }

            type FnNew = unsafe extern "C" fn(
                *const c_char,
                *const c_char,
                c_int,
                *const c_char,
                *const c_char,
                *const PaSampleSpec,
                *const c_void,
                *const PaBufferAttr,
                *mut c_int,
            ) -> *mut c_void;
            type FnWrite = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
            type FnFree = unsafe extern "C" fn(*mut c_void);

            let pa_new: FnNew = std::mem::transmute(p_new);
            let pa_write: FnWrite = std::mem::transmute(p_write);
            let pa_free: FnFree = std::mem::transmute(p_free);

            let spec = PaSampleSpec {
                format: 3, // PA_SAMPLE_S16LE
                rate: OUT_RATE,
                channels: 2,
            };
            let attr = PaBufferAttr {
                maxlength: u32::MAX,
                tlength: 960 * 4 * 2,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                fragsize: u32::MAX,
            };
            let mut err: c_int = 0;
            let s = pa_new(
                ptr::null(),
                b"Spam to Sats\0".as_ptr() as *const c_char,
                1, // PA_STREAM_PLAYBACK
                ptr::null(),
                b"Game Audio\0".as_ptr() as *const c_char,
                &spec,
                ptr::null(),
                &attr,
                &mut err,
            );
            if s.is_null() {
                return false;
            }

            let mut buf = vec![0i16; 960 * 2];
            loop {
                {
                    let mut m = mixer.lock().unwrap_or_else(|e| e.into_inner());
                    m.mix_into(&mut buf);
                }
                if pa_write(s, buf.as_ptr() as *const c_void, buf.len() * 2, &mut err) < 0 {
                    pa_free(s);
                    return false;
                }
            }
        }
    }

    pub fn try_alsa(mixer: &Arc<Mutex<MixerInner>>) -> bool {
        unsafe {
            let lib = dlopen(b"libasound.so.2\0".as_ptr() as *const c_char, RTLD_NOW);
            if lib.is_null() {
                return false;
            }
            let p_open = dlsym(lib, b"snd_pcm_open\0".as_ptr() as *const c_char);
            let p_params = dlsym(lib, b"snd_pcm_set_params\0".as_ptr() as *const c_char);
            let p_writei = dlsym(lib, b"snd_pcm_writei\0".as_ptr() as *const c_char);
            let p_recover = dlsym(lib, b"snd_pcm_recover\0".as_ptr() as *const c_char);
            let p_close = dlsym(lib, b"snd_pcm_close\0".as_ptr() as *const c_char);
            if p_open.is_null() || p_params.is_null() || p_writei.is_null() || p_recover.is_null() || p_close.is_null() {
                return false;
            }

            type FnOpen = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
            type FnParams = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
            type FnWritei = unsafe extern "C" fn(*mut c_void, *const c_void, c_ulong) -> c_long;
            type FnRecover = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
            type FnClose = unsafe extern "C" fn(*mut c_void) -> c_int;

            let snd_open: FnOpen = std::mem::transmute(p_open);
            let snd_params: FnParams = std::mem::transmute(p_params);
            let snd_writei: FnWritei = std::mem::transmute(p_writei);
            let snd_recover: FnRecover = std::mem::transmute(p_recover);
            let snd_close: FnClose = std::mem::transmute(p_close);

            let mut pcm: *mut c_void = ptr::null_mut();
            if snd_open(&mut pcm, b"default\0".as_ptr() as *const c_char, 0, 0) < 0 || pcm.is_null() {
                return false;
            }
            // SND_PCM_FORMAT_S16_LE = 2, SND_PCM_ACCESS_RW_INTERLEAVED = 3, soft_resample = 1, latency = 50_000 us
            if snd_params(pcm, 2, 3, 2, OUT_RATE, 1, 50_000) < 0 {
                snd_close(pcm);
                return false;
            }

            let frames = 960usize;
            let mut buf = vec![0i16; frames * 2];
            loop {
                {
                    let mut m = mixer.lock().unwrap_or_else(|e| e.into_inner());
                    m.mix_into(&mut buf);
                }
                let mut written = 0usize;
                while written < frames {
                    let ptr = buf.as_ptr().add(written * 2);
                    let res = snd_writei(pcm, ptr as *const c_void, (frames - written) as c_ulong);
                    if res < 0 {
                        if snd_recover(pcm, res as c_int, 1) < 0 {
                            snd_close(pcm);
                            return false;
                        }
                    } else {
                        written += res as usize;
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod win_audio {
    use super::{MixerInner, OUT_RATE};
    use std::ptr;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    #[repr(C)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            phwo: *mut usize,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: usize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: usize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: usize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: usize) -> u32;
        fn waveOutClose(hwo: usize) -> u32;
    }

    unsafe fn cleanup_winmm(hwo: usize, headers: &mut [Box<WaveHdr>], prepared: usize, hdr_size: u32) {
        let _ = waveOutReset(hwo);
        for h in headers.iter_mut().take(prepared) {
            let _ = waveOutUnprepareHeader(hwo, h.as_mut(), hdr_size);
        }
        let _ = waveOutClose(hwo);
    }

    const WAVE_MAPPER: u32 = u32::MAX;
    const WHDR_DONE: u32 = 0x0000_0001;

    pub fn try_winmm(mixer: &Arc<Mutex<MixerInner>>) -> bool {
        unsafe {
            let fmt = WaveFormatEx {
                w_format_tag: 1, // WAVE_FORMAT_PCM
                n_channels: 2,
                n_samples_per_sec: OUT_RATE,
                n_avg_bytes_per_sec: OUT_RATE * 4,
                n_block_align: 4,
                w_bits_per_sample: 16,
                cb_size: 0,
            };
            let mut hwo: usize = 0;
            if waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) != 0 || hwo == 0 {
                return false;
            }

            const BUFS: usize = 4;
            const FRAMES: usize = 960; // 20 ms at 48 kHz
            let mut pcm_buffers: Vec<Box<[i16]>> = (0..BUFS).map(|_| vec![0i16; FRAMES * 2].into_boxed_slice()).collect();
            let mut headers: Vec<Box<WaveHdr>> = (0..BUFS)
                .map(|i| {
                    Box::new(WaveHdr {
                        lp_data: pcm_buffers[i].as_mut_ptr() as *mut u8,
                        dw_buffer_length: (FRAMES * 4) as u32,
                        dw_bytes_recorded: 0,
                        dw_user: 0,
                        dw_flags: 0,
                        dw_loops: 0,
                        lp_next: ptr::null_mut(),
                        reserved: 0,
                    })
                })
                .collect();

            let hdr_size = std::mem::size_of::<WaveHdr>() as u32;
            for i in 0..BUFS {
                if waveOutPrepareHeader(hwo, headers[i].as_mut(), hdr_size) != 0 {
                    cleanup_winmm(hwo, &mut headers, i, hdr_size);
                    return false;
                }
                {
                    let mut m = mixer.lock().unwrap_or_else(|e| e.into_inner());
                    m.mix_into(&mut pcm_buffers[i]);
                }
                if waveOutWrite(hwo, headers[i].as_mut(), hdr_size) != 0 {
                    cleanup_winmm(hwo, &mut headers, i + 1, hdr_size);
                    return false;
                }
            }

            loop {
                let mut wrote_any = false;
                for i in 0..BUFS {
                    let flags = std::ptr::read_volatile(&headers[i].dw_flags);
                    if (flags & WHDR_DONE) != 0 {
                        {
                            let mut m = mixer.lock().unwrap_or_else(|e| e.into_inner());
                            m.mix_into(&mut pcm_buffers[i]);
                        }
                        headers[i].dw_flags &= !WHDR_DONE;
                        if waveOutWrite(hwo, headers[i].as_mut(), hdr_size) != 0 {
                            cleanup_winmm(hwo, &mut headers, BUFS, hdr_size);
                            return false;
                        }
                        wrote_any = true;
                    }
                }
                if !wrote_any {
                    thread::sleep(Duration::from_millis(4));
                }
            }
        }
    }
}
