use reqwest::cookie::Jar;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, ORIGIN, REFERER, USER_AGENT,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::error::{Result, SyricsError};
use crate::lrc::{LyricsResponse, TrackData};
use crate::totp::Totp;

const TOKEN_URL: &str = "https://open.spotify.com/api/token";
const SERVER_TIME_URL: &str = "https://open.spotify.com/api/server-time";
const SPOTIFY_HOME_URL: &str = "https://open.spotify.com/";
const CLIENT_VERSION: &str = "1.2.46.25.g7f189073";
const LYRICS_BASE_URL: &str = "https://spclient.wg.spotify.com/color-lyrics/v2/track";

#[derive(Debug, Deserialize)]
struct TokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct ServerTimeResponse {
    #[serde(rename = "serverTime")]
    server_time: i64,
}

#[derive(Debug, Deserialize)]
struct SpotifyUser {
    pub display_name: String,
    pub country: String,
    #[allow(dead_code)]
    pub id: String,
}

#[derive(Debug, Deserialize)]
struct CurrentlyPlaying {
    pub item: Option<SpotifyTrack>,
}

#[derive(Debug, Deserialize)]
struct SpotifyTrack {
    pub id: String,
    pub name: String,
    pub duration_ms: u64,
    pub track_number: u32,
    pub explicit: bool,
    pub album: SpotifyAlbum,
    pub artists: Vec<SpotifyArtist>,
    pub external_urls: ExternalUrls,
}

#[derive(Debug, Deserialize)]
struct SpotifyAlbum {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub release_date: String,
    pub total_tracks: u32,
    pub artists: Vec<SpotifyArtist>,
    #[allow(dead_code)]
    pub images: Vec<SpotifyImage>,
}

#[derive(Debug, Deserialize)]
struct SpotifyArtist {
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct SpotifyImage {
    #[allow(dead_code)]
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct ExternalUrls {
    pub spotify: String,
}

#[derive(Debug, Deserialize)]
struct AlbumResponse {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub total_tracks: u32,
    pub artists: Vec<SpotifyArtist>,
}

#[derive(Debug, Deserialize)]
struct AlbumTracksResponse {
    pub items: Vec<AlbumTrackItem>,
}

#[derive(Debug, Deserialize)]
struct AlbumTrackItem {
    pub id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PlaylistResponse {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub owner: PlaylistOwner,
    pub collaborative: bool,
    pub tracks: PlaylistTracks,
}

#[derive(Debug, Deserialize)]
struct PlaylistOwner {
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
struct PlaylistTracks {
    pub total: u32,
}

#[derive(Debug, Deserialize)]
struct PlaylistTracksResponse {
    pub items: Vec<PlaylistTrackItem>,
}

#[derive(Debug, Deserialize)]
struct PlaylistTrackItem {
    pub track: Option<SpotifyTrack>,
}

#[derive(Debug, Deserialize)]
struct TracksResponse {
    pub tracks: Vec<Option<SpotifyTrack>>,
}

#[derive(Debug, Deserialize)]
struct UserPlaylistsResponse {
    pub items: Vec<UserPlaylistItem>,
}

#[derive(Debug, Deserialize)]
struct UserPlaylistItem {
    pub id: String,
    pub name: String,
    pub external_urls: ExternalUrls,
}

#[derive(Debug, Deserialize)]
struct UserAlbumsResponse {
    pub items: Vec<UserAlbumItem>,
}

#[derive(Debug, Deserialize)]
struct UserAlbumItem {
    pub album: UserAlbumData,
}

#[derive(Debug, Deserialize)]
struct UserAlbumData {
    pub id: String,
    pub name: String,
    pub external_urls: ExternalUrls,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    pub tracks: SearchTracks,
}

#[derive(Debug, Deserialize)]
struct SearchTracks {
    pub items: Vec<SpotifyTrack>,
}

/// Album information returned by the API.
#[derive(Debug, Clone)]
pub struct AlbumInfo {
    /// Album name
    pub name: String,
    /// Artist name(s)
    pub artists: String,
    /// Total number of tracks
    pub total_tracks: u32,
}

/// Playlist information returned by the API.
#[derive(Debug, Clone)]
pub struct PlaylistInfo {
    /// Playlist name
    pub name: String,
    /// Playlist owner's display name
    pub owner: String,
    /// Total number of tracks
    pub total_tracks: u32,
    /// Whether the playlist is collaborative
    pub collaborative: bool,
}

/// Main client for interacting with Spotify lyrics API.
///
/// # Example
///
/// ```rust,no_run
/// use syrics::Syrics;
///
/// #[tokio::main]
/// async fn main() -> Result<(), syrics::SyricsError> {
///     let client = Syrics::new("your_sp_dc_cookie").await?;
///     let lyrics = client.get_lyrics("track_id").await?;
///     println!("{}", lyrics.to_plain_text());
///     Ok(())
/// }
/// ```
pub struct SpotifyClient {
    client: reqwest::Client,
    token: String,
}

impl SpotifyClient {
    /// Create a new Syrics client with the given sp_dc cookie.
    ///
    /// # Arguments
    ///
    /// * `sp_dc` - Your Spotify sp_dc cookie value from open.spotify.com
    ///
    /// # Errors
    ///
    /// Returns `SyricsError::NotValidSpDc` if the cookie is invalid or expired.
    pub async fn new(sp_dc: &str) -> Result<Self> {
        let jar = Arc::new(Jar::default());
        let url = SPOTIFY_HOME_URL.parse().unwrap();
        jar.add_cookie_str(&format!("sp_dc={}", sp_dc), &url);

        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(ORIGIN, HeaderValue::from_static(SPOTIFY_HOME_URL));
        headers.insert(REFERER, HeaderValue::from_static(SPOTIFY_HOME_URL));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36",
            ),
        );
        headers.insert(
            "spotify-app-version",
            HeaderValue::from_static(CLIENT_VERSION),
        );
        headers.insert("app-platform", HeaderValue::from_static("WebPlayer"));

        let client = reqwest::Client::builder()
            .cookie_provider(jar)
            .default_headers(headers)
            .build()?;

        // Get TOTP
        let totp = Totp::new().await?;

        // Get server time
        let time_resp: ServerTimeResponse = client
            .get(SERVER_TIME_URL)
            .send()
            .await?
            .json()
            .await?;

        let server_time_ms = time_resp.server_time * 1000;
        let totp_code = totp.generate(server_time_ms);

        // Get access token
        let token_resp: TokenResponse = client
            .get(TOKEN_URL)
            .query(&[
                ("reason", "init"),
                ("productType", "web-player"),
                ("totp", &totp_code),
                ("totpVer", &totp.version),
                ("ts", &server_time_ms.to_string()),
            ])
            .send()
            .await?
            .json()
            .await
            .map_err(|_| SyricsError::NotValidSpDc)?;

        Ok(Self {
            client,
            token: token_resp.access_token,
        })
    }

    fn auth_header(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.token)).unwrap(),
        );
        headers
    }

    /// Get the authenticated user's display name and country.
    ///
    /// # Returns
    ///
    /// A tuple of (display_name, country_code)
    pub async fn get_user(&self) -> Result<(String, String)> {
        let resp = self
            .client
            .get("https://api.spotify.com/v1/me")
            .headers(self.auth_header())
            .send()
            .await?;
        
        if resp.status() == 429 {
            return Err(SyricsError::SpotifyApi("Rate limited (429). Please wait and try again.".to_string()));
        }
        
        if !resp.status().is_success() {
            return Err(SyricsError::NotValidSpDc);
        }
        
        let user: SpotifyUser = resp.json().await
            .map_err(|_| SyricsError::NotValidSpDc)?;

        Ok((user.display_name, user.country))
    }

    /// Get the URL of the currently playing song.
    ///
    /// # Errors
    ///
    /// Returns `SyricsError::NoSongPlaying` if no song is playing.
    pub async fn get_current_song(&self) -> Result<String> {
        let resp: CurrentlyPlaying = self
            .client
            .get("https://api.spotify.com/v1/me/player/currently-playing")
            .headers(self.auth_header())
            .send()
            .await?
            .json()
            .await
            .map_err(|_| SyricsError::NoSongPlaying)?;

        resp.item
            .map(|t| t.external_urls.spotify)
            .ok_or(SyricsError::NoSongPlaying)
    }

    /// Get lyrics for a track by its Spotify ID.
    ///
    /// # Arguments
    ///
    /// * `track_id` - The Spotify track ID (e.g., "3n3Ppam7vgaVa1iaRUc9Lp")
    ///
    /// # Errors
    ///
    /// Returns `SyricsError::LyricsNotFound` if lyrics are not available.
    pub async fn get_lyrics(&self, track_id: &str) -> Result<LyricsResponse> {
        let url = format!("{}/{}", LYRICS_BASE_URL, track_id);
        let resp = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .query(&[("format", "json"), ("market", "from_token")])
            .send()
            .await?;

        if resp.status().is_success() {
            resp.json().await.map_err(|_| SyricsError::LyricsNotFound)
        } else {
            Err(SyricsError::LyricsNotFound)
        }
    }

    /// Get album information by its Spotify ID.
    ///
    /// # Arguments
    ///
    /// * `album_id` - The Spotify album ID
    ///
    /// # Returns
    ///
    /// Album information including name, artists, and track count.
    pub async fn get_album(&self, album_id: &str) -> Result<AlbumInfo> {
        let url = format!("https://api.spotify.com/v1/albums/{}", album_id);
        let resp: AlbumResponse = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .send()
            .await?
            .json()
            .await
            .map_err(|_| SyricsError::AlbumNotFound(album_id.to_string()))?;

        let artists = resp
            .artists
            .iter()
            .map(|a| a.name.clone())
            .collect::<Vec<_>>()
            .join(", ");

        Ok(AlbumInfo {
            name: resp.name,
            artists,
            total_tracks: resp.total_tracks,
        })
    }

    /// Get all track IDs from an album.
    ///
    /// # Arguments
    ///
    /// * `album_id` - The Spotify album ID
    pub async fn get_album_track_ids(&self, album_id: &str) -> Result<Vec<String>> {
        let album = self.get_album(album_id).await?;
        let mut tracks = Vec::new();
        let mut offset = 0;

        while offset < album.total_tracks {
            let url = format!("https://api.spotify.com/v1/albums/{}/tracks", album_id);
            let resp: AlbumTracksResponse = self
                .client
                .get(&url)
                .headers(self.auth_header())
                .query(&[
                    ("offset", offset.to_string()),
                    ("limit", "50".to_string()),
                ])
                .send()
                .await?
                .json()
                .await?;

            for item in resp.items {
                if let Some(id) = item.id {
                    tracks.push(id);
                }
            }
            offset += 50;
        }

        Ok(tracks)
    }

    /// Get playlist information by its Spotify ID.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - The Spotify playlist ID
    pub async fn get_playlist(&self, playlist_id: &str) -> Result<PlaylistInfo> {
        let url = format!("https://api.spotify.com/v1/playlists/{}", playlist_id);
        let resp: PlaylistResponse = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .send()
            .await?
            .json()
            .await
            .map_err(|_| SyricsError::PlaylistNotFound(playlist_id.to_string()))?;

        Ok(PlaylistInfo {
            name: resp.name,
            owner: resp.owner.display_name,
            total_tracks: resp.tracks.total,
            collaborative: resp.collaborative,
        })
    }

    /// Get all track IDs from a playlist.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - The Spotify playlist ID
    pub async fn get_playlist_track_ids(&self, playlist_id: &str) -> Result<Vec<String>> {
        let playlist = self.get_playlist(playlist_id).await?;
        let mut tracks = Vec::new();
        let mut offset = 0;

        while offset < playlist.total_tracks {
            let url = format!(
                "https://api.spotify.com/v1/playlists/{}/tracks",
                playlist_id
            );
            let resp: PlaylistTracksResponse = self
                .client
                .get(&url)
                .headers(self.auth_header())
                .query(&[
                    ("offset", offset.to_string()),
                    ("limit", "100".to_string()),
                ])
                .send()
                .await?
                .json()
                .await?;

            for item in resp.items {
                if let Some(track) = item.track {
                    tracks.push(track.id);
                }
            }
            offset += 100;
        }

        Ok(tracks)
    }

    /// Get track metadata for multiple track IDs.
    ///
    /// # Arguments
    ///
    /// * `track_ids` - A slice of Spotify track IDs
    pub async fn get_tracks(&self, track_ids: &[String]) -> Result<Vec<TrackData>> {
        let mut all_tracks = Vec::new();

        for chunk in track_ids.chunks(50) {
            let ids = chunk.join(",");
            let url = "https://api.spotify.com/v1/tracks";
            let resp: TracksResponse = self
                .client
                .get(url)
                .headers(self.auth_header())
                .query(&[("ids", &ids)])
                .send()
                .await?
                .json()
                .await?;

            for track_opt in resp.tracks {
                if let Some(track) = track_opt {
                    all_tracks.push(TrackData {
                        id: track.id,
                        name: track.name,
                        album_name: track.album.name,
                        artist: track
                            .artists
                            .iter()
                            .map(|a| a.name.clone())
                            .collect::<Vec<_>>()
                            .join(", "),
                        album_artist: track
                            .album
                            .artists
                            .iter()
                            .map(|a| a.name.clone())
                            .collect::<Vec<_>>()
                            .join(", "),
                        duration_ms: track.duration_ms,
                        track_number: track.track_number,
                        total_tracks: track.album.total_tracks,
                        release_date: track.album.release_date,
                        explicit: track.explicit,
                    });
                }
            }
        }

        Ok(all_tracks)
    }

    /// Get a single track's metadata.
    ///
    /// # Arguments
    ///
    /// * `track_id` - The Spotify track ID
    pub async fn get_track(&self, track_id: &str) -> Result<TrackData> {
        let tracks = self.get_tracks(&[track_id.to_string()]).await?;
        tracks
            .into_iter()
            .next()
            .ok_or_else(|| SyricsError::TrackNotFound(track_id.to_string()))
    }

    /// Search for a track by title and album.
    ///
    /// # Arguments
    ///
    /// * `title` - The track title
    /// * `album` - The album name
    ///
    /// # Returns
    ///
    /// The first matching track, if found.
    pub async fn search_track(&self, title: &str, album: &str) -> Result<Option<TrackData>> {
        let query = format!("track:{} album:{}", title, album);
        let url = "https://api.spotify.com/v1/search";
        let resp: SearchResponse = self
            .client
            .get(url)
            .headers(self.auth_header())
            .query(&[
                ("q", &query),
                ("type", &"track".to_string()),
                ("limit", &"1".to_string()),
            ])
            .send()
            .await?
            .json()
            .await?;

        if let Some(track) = resp.tracks.items.into_iter().next() {
            Ok(Some(TrackData {
                id: track.id,
                name: track.name,
                album_name: track.album.name,
                artist: track
                    .artists
                    .iter()
                    .map(|a| a.name.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                album_artist: track
                    .album
                    .artists
                    .iter()
                    .map(|a| a.name.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                duration_ms: track.duration_ms,
                track_number: track.track_number,
                total_tracks: track.album.total_tracks,
                release_date: track.album.release_date,
                explicit: track.explicit,
            }))
        } else {
            Ok(None)
        }
    }

    /// Get the user's playlists.
    ///
    /// # Returns
    ///
    /// A list of (id, name, url) tuples for each playlist.
    pub async fn get_user_playlists(&self) -> Result<Vec<(String, String, String)>> {
        let resp: UserPlaylistsResponse = self
            .client
            .get("https://api.spotify.com/v1/me/playlists")
            .headers(self.auth_header())
            .send()
            .await?
            .json()
            .await?;

        Ok(resp
            .items
            .into_iter()
            .map(|p| (p.id, p.name, p.external_urls.spotify))
            .collect())
    }

    /// Get the user's saved albums.
    ///
    /// # Returns
    ///
    /// A list of (id, name, url) tuples for each album.
    pub async fn get_user_albums(&self) -> Result<Vec<(String, String, String)>> {
        let resp: UserAlbumsResponse = self
            .client
            .get("https://api.spotify.com/v1/me/albums")
            .headers(self.auth_header())
            .send()
            .await?
            .json()
            .await?;

        Ok(resp
            .items
            .into_iter()
            .map(|a| (a.album.id, a.album.name, a.album.external_urls.spotify))
            .collect())
    }
}
