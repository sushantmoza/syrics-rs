use thiserror::Error;

/// Errors that can occur when using the Syrics library.
#[derive(Error, Debug)]
pub enum SyricsError {
    /// The sp_dc cookie is invalid or expired.
    /// Get a fresh cookie from Spotify Web Player.
    #[error("sp_dc cookie is invalid or expired. Please get a fresh cookie from open.spotify.com")]
    NotValidSpDc,

    /// No song is currently playing on the user's account.
    #[error("No song is currently playing")]
    NoSongPlaying,

    /// Failed to generate TOTP for authentication.
    #[error("Failed to generate authentication token: {0}")]
    TotpGeneration(String),

    /// Lyrics were not found for the requested track.
    #[error("Lyrics not found for this track")]
    LyricsNotFound,

    /// HTTP request to Spotify API failed.
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// Failed to parse JSON response.
    #[error("Failed to parse response: {0}")]
    Json(#[from] serde_json::Error),

    /// IO operation failed.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Generic Spotify API error.
    #[error("Spotify API error: {0}")]
    SpotifyApi(String),

    /// Invalid URL or ID format.
    #[error("Invalid URL or ID format")]
    InvalidInput,

    /// Track not found.
    #[error("Track not found: {0}")]
    TrackNotFound(String),

    /// Album not found.
    #[error("Album not found: {0}")]
    AlbumNotFound(String),

    /// Playlist not found.
    #[error("Playlist not found: {0}")]
    PlaylistNotFound(String),
}

/// Result type alias using SyricsError.
pub type Result<T> = std::result::Result<T, SyricsError>;
