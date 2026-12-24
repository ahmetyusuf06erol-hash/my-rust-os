use core::marker::PhantomData;

/// A playlist of tracks with a fixed size.
pub struct Playlist<T, const N: usize> {
    tracks: [T; N],
    cur: usize,
    shuffle: bool,
    repeat: bool,
    _marker: PhantomData<T>,
}

impl<T, const N: usize> Playlist<T, N> {
    /// Creates a new playlist with the given tracks.
    pub const fn new(tracks: [T; N]) -> Self {
        Self {
            tracks,
            cur: 0,
            shuffle: false,
            repeat: false,
            _marker: PhantomData,
        }
    }

    /// Advances to the next track in the playlist.
    pub fn next_track(&mut self) {
        self.cur = (self.cur + 1) % N;
    }

    /// Moves to the previous track in the playlist.
    pub fn prev_track(&mut self) {
        self.cur = (self.cur + N - 1) % N;
    }

    /// Sets whether the playlist should shuffle tracks.
    pub fn set_shuffle(&mut self, shuffle: bool) {
        self.shuffle = shuffle;
    }

    /// Sets whether the playlist should repeat tracks.
    pub fn set_repeat(&mut self, repeat: bool) {
        self.repeat = repeat;
    }

    /// Returns a reference to the current track.
    pub fn get_current_track(&self) -> &T {
        &self.tracks[self.cur]
    }

    /// Returns a mutable reference to the current track.
    pub fn get_current_track_mut(&mut self) -> &mut T {
        &mut self.tracks[self.cur]
    }

    /// Returns the total number of tracks in the playlist.
    pub const fn len(&self) -> usize {
        N
    }
}
