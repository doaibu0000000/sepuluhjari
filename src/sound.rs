use std::f32::consts::PI;

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundA(psz_sound: *const u8, hmod: *mut std::ffi::c_void, fdw_sound: u32) -> i32;
}

#[cfg(target_os = "windows")]
const SND_ASYNC: u32 = 0x0001;
#[cfg(target_os = "windows")]
const SND_NODEFAULT: u32 = 0x0002;
#[cfg(target_os = "windows")]
const SND_MEMORY: u32 = 0x0004;

pub struct SoundEngine {
    click_wav: Vec<u8>,
    space_wav: Vec<u8>,
    error_wav: Vec<u8>,
    slowdown_wav: Vec<u8>,
    ok_wav: Vec<u8>,
    good_wav: Vec<u8>,
}

impl SoundEngine {
    pub fn new() -> Self {
        Self {
            click_wav: synth_click(620.0, 170.0, 0.032, 0.42),
            space_wav: synth_click(260.0, 95.0, 0.042, 0.45),
            error_wav: synth_error(195.0, 120.0, 0.125, 0.48),
            slowdown_wav: synth_tone_seq(&[(520.0, 0.06)], 0.25),
            ok_wav: synth_tone_seq(&[(440.0, 0.09), (554.37, 0.14)], 0.35),
            good_wav: synth_tone_seq(&[(523.25, 0.08), (659.25, 0.08), (783.99, 0.09), (1046.5, 0.20)], 0.36),
        }
    }

    pub fn play_key(&self, is_space: bool, enabled: bool, volume: f32) {
        if !enabled || volume <= 0.01 {
            return;
        }
        let wav = if is_space { &self.space_wav } else { &self.click_wav };
        play_wav_memory(wav);
    }

    pub fn play_error(&self, enabled: bool, volume: f32) {
        if !enabled || volume <= 0.01 {
            return;
        }
        play_wav_memory(&self.error_wav);
    }

    pub fn play_slowdown(&self, enabled: bool, volume: f32) {
        if !enabled || volume <= 0.01 {
            return;
        }
        play_wav_memory(&self.slowdown_wav);
    }

    pub fn play_result(&self, is_good: bool, enabled: bool, volume: f32) {
        if !enabled || volume <= 0.01 {
            return;
        }
        play_wav_memory(if is_good { &self.good_wav } else { &self.ok_wav });
    }
}

fn play_wav_memory(wav: &[u8]) {
    #[cfg(target_os = "windows")]
    unsafe {
        PlaySoundA(
            wav.as_ptr(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = wav;
    }
}

fn build_pcm_wav(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let file_size = 36 + data_bytes;
    let mut out = Vec::with_capacity((44 + data_bytes) as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    out.extend_from_slice(&1u16.to_le_bytes());  // Mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // Byte rate
    out.extend_from_slice(&2u16.to_le_bytes());  // Block align
    out.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn synth_click(f_start: f32, f_end: f32, dur_sec: f32, amp: f32) -> Vec<u8> {
    let sr = 22_050u32;
    let n = (sr as f32 * dur_sec) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let p = i as f32 / n.max(1) as f32;
        let freq = f_start * (f_end / f_start).powf(p);
        let env = (1.0 - p).powf(2.2);
        phase += 2.0 * PI * freq / sr as f32;
        // Crisp triangle + slight click transient
        let tri = (2.0 / PI) * phase.sin().asin();
        let val = (tri * env * amp).clamp(-1.0, 1.0);
        samples.push((val * i16::MAX as f32) as i16);
    }
    build_pcm_wav(&samples, sr)
}

fn synth_error(f_start: f32, f_end: f32, dur_sec: f32, amp: f32) -> Vec<u8> {
    let sr = 22_050u32;
    let n = (sr as f32 * dur_sec) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0_f32;
    for i in 0..n {
        let p = i as f32 / n.max(1) as f32;
        let freq = f_start + (f_end - f_start) * p;
        let env = (1.0 - p).powf(1.4);
        phase += 2.0 * PI * freq / sr as f32;
        let saw = 2.0 * ((phase / (2.0 * PI)).fract()) - 1.0;
        let val = (saw * env * amp).clamp(-1.0, 1.0);
        samples.push((val * i16::MAX as f32) as i16);
    }
    build_pcm_wav(&samples, sr)
}

fn synth_tone_seq(notes: &[(f32, f32)], amp: f32) -> Vec<u8> {
    let sr = 22_050u32;
    let mut samples = Vec::new();
    for &(freq, dur) in notes {
        let n = (sr as f32 * dur) as usize;
        for i in 0..n {
            let p = i as f32 / n.max(1) as f32;
            let attack = (p / 0.08).min(1.0);
            let decay = (1.0 - p).powf(1.3);
            let t = i as f32 / sr as f32;
            let val = ((2.0 * PI * freq * t).sin() * attack * decay * amp).clamp(-1.0, 1.0);
            samples.push((val * i16::MAX as f32) as i16);
        }
    }
    build_pcm_wav(&samples, sr)
}
