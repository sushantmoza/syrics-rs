use serde::Deserialize;

/// A single line of lyrics with timing information.
#[derive(Debug, Clone, Deserialize)]
pub struct LyricsLine {
    /// Start time in milliseconds
    #[serde(rename = "startTimeMs")]
    pub start_time_ms: String,
    /// The lyrics text for this line
    pub words: String,
}

/// Lyrics data containing sync type and all lines.
#[derive(Debug, Clone, Deserialize)]
pub struct Lyrics {
    /// "LINE_SYNCED" for synced lyrics, "UNSYNCED" for plain lyrics
    #[serde(rename = "syncType")]
    pub sync_type: String,
    /// All lyrics lines
    pub lines: Vec<LyricsLine>,
}

impl Lyrics {
    /// Check if lyrics are synced (have timing information)
    pub fn is_synced(&self) -> bool {
        self.sync_type == "LINE_SYNCED"
    }
}

/// Response wrapper for lyrics from Spotify API.
#[derive(Debug, Clone, Deserialize)]
pub struct LyricsResponse {
    /// The lyrics data
    pub lyrics: Lyrics,
}

impl LyricsResponse {
    /// Format lyrics as plain text (words only, no timing)
    pub fn to_plain_text(&self) -> String {
        self.lyrics
            .lines
            .iter()
            .map(|line| line.words.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Format lyrics as LRC with timing information
    pub fn to_lrc(&self, track: &TrackData) -> String {
        format_lrc(self, track, true)
    }

    /// Format lyrics as LRC without timing (plain text in LRC container)
    pub fn to_lrc_unsynced(&self, track: &TrackData) -> String {
        format_lrc(self, track, false)
    }
}

/// Track metadata used for formatting and identification.
#[derive(Debug, Clone)]
pub struct TrackData {
    /// Spotify track ID
    pub id: String,
    /// Track name/title
    pub name: String,
    /// Album name
    pub album_name: String,
    /// Artist name(s), comma-separated
    pub artist: String,
    /// Album artist name(s), comma-separated
    pub album_artist: String,
    /// Track duration in milliseconds
    pub duration_ms: u64,
    /// Track number on the album
    pub track_number: u32,
    /// Total tracks on the album
    pub total_tracks: u32,
    /// Release date (YYYY-MM-DD format)
    pub release_date: String,
    /// Whether the track is marked explicit
    pub explicit: bool,
}

/// Format lyrics as LRC (synced lyrics file format).
pub fn format_lrc(lyrics: &LyricsResponse, track: &TrackData, synced: bool) -> String {
    let mut lrc_lines = Vec::new();

    // Header
    let minutes = track.duration_ms / 60000;
    let seconds = (track.duration_ms % 60000) as f64 / 1000.0;

    lrc_lines.push(format!("[ti:{}]", track.name));
    lrc_lines.push(format!("[al:{}]", track.album_name));
    lrc_lines.push(format!("[ar:{}]", track.artist));
    lrc_lines.push(format!("[length:{:02}:{:05.2}]", minutes, seconds));

    // Lyrics lines
    for line in &lyrics.lyrics.lines {
        if lyrics.lyrics.sync_type == "UNSYNCED" || !synced {
            lrc_lines.push(line.words.clone());
        } else {
            let duration_ms: u64 = line.start_time_ms.parse().unwrap_or(0);
            let mins = duration_ms / 60000;
            let secs = (duration_ms % 60000) as f64 / 1000.0;
            lrc_lines.push(format!("[{:02}:{:05.2}] {}", mins, secs, line.words));
        }
    }

    lrc_lines.join("\n")
}
