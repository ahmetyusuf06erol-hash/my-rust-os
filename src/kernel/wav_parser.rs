#![allow(dead_code)]
// Real RIFF/WAVE PCM Audio Header & 24-Bar Waveform / Tone Extractor for ReactOS .WAV Media

#[derive(Copy, Clone)]
pub struct WavInfo {
    pub valid: bool,
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub data_bytes: u32,
    pub duration_ms: u32,
    pub bars: [u8; 24],
    pub notes_hz: [u32; 6],
}

impl WavInfo {
    pub const fn empty() -> Self {
        Self {
            valid: false,
            channels: 1,
            sample_rate: 22050,
            bits_per_sample: 16,
            data_bytes: 0,
            duration_ms: 0,
            bars: [8; 24],
            notes_hz: [523, 659, 784, 1046, 784, 1046],
        }
    }
}

pub fn parse_wav_pcm(data: &[u8]) -> WavInfo {
    let mut info = WavInfo::empty();
    if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return info;
    }
    let mut pos = 12usize;
    let mut byte_rate = 44100u32;
    let mut data_off = 44usize;
    let mut data_len = data.len().saturating_sub(44);
    let mut full_len = data_len;

    while pos + 8 <= data.len() {
        let cid = &data[pos..pos + 4];
        let csz = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]) as usize;
        let body = pos + 8;
        if cid == b"fmt " && body + 16 <= data.len() {
            info.channels = u16::from_le_bytes([data[body + 2], data[body + 3]]).max(1);
            info.sample_rate = u32::from_le_bytes([data[body + 4], data[body + 5], data[body + 6], data[body + 7]]).max(8000);
            byte_rate = u32::from_le_bytes([data[body + 8], data[body + 9], data[body + 10], data[body + 11]]).max(1);
            info.bits_per_sample = u16::from_le_bytes([data[body + 14], data[body + 15]]);
        } else if cid == b"data" {
            data_off = body;
            data_len = csz.min(data.len().saturating_sub(body));
            full_len = csz;
            break;
        }
        pos = body.saturating_add(csz + (csz & 1));
    }

    info.valid = true;
    info.data_bytes = full_len as u32;
    info.duration_ms = ((full_len as u64 * 1000) / (byte_rate as u64)).min(999_999) as u32;

    if data_len >= 48 {
        let slice_sz = (data_len / 24).max(2);
        for bi in 0..24usize {
            let s0 = data_off + bi * slice_sz;
            let s1 = (s0 + slice_sz).min(data_off + data_len).min(data.len());
            let mut peak: u32 = 0;
            if info.bits_per_sample == 16 {
                let mut k = s0;
                let step = (((s1.saturating_sub(s0)) / 32).max(2)) & !1;
                while k + 1 < s1 {
                    let smp = i16::from_le_bytes([data[k], data[k + 1]]) as i32;
                    let a = smp.unsigned_abs();
                    if a > peak { peak = a; }
                    k += step.max(2);
                }
                info.bars[bi] = ((peak * 58) / 32768).clamp(5, 58) as u8;
            } else {
                let mut k = s0;
                while k < s1 {
                    let d = (data[k] as i32 - 128).unsigned_abs();
                    if d > peak { peak = d; }
                    k += 4;
                }
                info.bars[bi] = ((peak * 58) / 128).clamp(5, 58) as u8;
            }
        }
        // Estimate 6 zero-crossing frequencies across the WAV for real PC-Speaker synth playback!
        let seg = (data_len / 6).max(4);
        for ni in 0..6usize {
            let a0 = data_off + ni * seg;
            let a1 = (a0 + seg.min(4096)).min(data.len());
            let mut zc = 0u32;
            let mut prev_pos = false;
            let mut k = a0;
            while k + 1 < a1 {
                let v = if info.bits_per_sample == 16 {
                    i16::from_le_bytes([data[k], data[k + 1]]) as i32
                } else {
                    data[k] as i32 - 128
                };
                let cur_pos = v >= 0;
                if cur_pos != prev_pos {
                    zc += 1;
                    prev_pos = cur_pos;
                }
                k += if info.bits_per_sample == 16 { 2 * info.channels as usize } else { info.channels as usize }.max(1);
            }
            let frames = ((a1.saturating_sub(a0)) / 2).max(1) as u32;
            let hz = ((zc * info.sample_rate) / (frames * 2).max(1)).clamp(260, 1560);
            info.notes_hz[ni] = hz;
        }
    }
    info
}
