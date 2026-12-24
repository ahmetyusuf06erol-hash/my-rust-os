#![allow(dead_code)]
#[derive(Copy, Clone)]
pub struct PcmChannel {
    pub active: bool,
    pub vol: u8,
    pub freq_hz: u32,
    pub phase: u32,
}

pub struct WinMmMixer {
    pub master_vol: u8,
    pub channels: [PcmChannel; 4],
}

impl WinMmMixer {
    pub const fn new() -> Self {
        WinMmMixer {
            master_vol: 255,
            channels: [
                PcmChannel {
                    active: false,
                    vol: 255,
                    freq_hz: 440,
                    phase: 0,
                },
                PcmChannel {
                    active: false,
                    vol: 255,
                    freq_hz: 440,
                    phase: 0,
                },
                PcmChannel {
                    active: false,
                    vol: 255,
                    freq_hz: 440,
                    phase: 0,
                },
                PcmChannel {
                    active: false,
                    vol: 255,
                    freq_hz: 440,
                    phase: 0,
                },
            ],
        }
    }

    pub fn play_tone(&mut self, ch: usize, hz: u32, vol: u8) {
        if ch < self.channels.len() {
            self.channels[ch] = PcmChannel {
                active: true,
                vol,
                freq_hz: hz,
                phase: 0,
            };
        }
    }

    pub fn mix_sample(&mut self, sample_rate: u32) -> i16 {
        let mut sample = 0i32;
        for channel in &mut self.channels {
            if channel.active {
                let period = sample_rate / channel.freq_hz;
                let value = if channel.phase < period / 2 {
                    32767
                } else {
                    -32768
                };
                sample += (value as i32 * channel.vol as i32) / 255;
                channel.phase = (channel.phase + 1) % period;
            }
        }
        ((sample * self.master_vol as i32) / 255) as i16
    }
}
