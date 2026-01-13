// Syrics-rs - A Rust library to fetch synced lyrics from Spotify
// Copyright (C) 2024 - Ported from akashrchandran/syrics
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//
// Original Python library: https://github.com/akashrchandran/syrics
// Original author: Akash R Chandran (@akashrchandran)

//! # Syrics
//!
//! A Rust library to fetch synced lyrics from Spotify.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use syrics::Syrics;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), syrics::SyricsError> {
//!     // Initialize with your sp_dc cookie from Spotify
//!     let client = Syrics::new("your_sp_dc_cookie").await?;
//!
//!     // Get lyrics for a track by ID
//!     let lyrics = client.get_lyrics("track_id").await?;
//!     println!("{}", lyrics.to_plain_text());
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Getting your sp_dc cookie
//!
//! 1. Open <https://open.spotify.com> in your browser and log in
//! 2. Open Developer Tools (F12) → Application → Cookies
//! 3. Find `sp_dc` and copy its value

mod api;
mod error;
mod lrc;
mod totp;

pub use api::SpotifyClient as Syrics;
pub use api::{AlbumInfo, PlaylistInfo};
pub use error::{Result, SyricsError};
pub use lrc::{Lyrics, LyricsLine, LyricsResponse, TrackData};
