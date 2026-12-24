#[derive(Debug, Clone, Copy)]
pub enum TransportState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioPlayer {
    pub transport_state: TransportState,
    pub track_idx: usize,
    pub pos_sec: u32,
    pub dur_sec: u32,
    pub progress_pct: u8,
}
