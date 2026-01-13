//! CLI example for syrics library
//!
//! Run with: cargo run --example cli -- <spotify_url>

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use regex::Regex;
use syrics::{Syrics, SyricsError};

#[derive(Parser)]
#[command(name = "syrics")]
#[command(about = "Download synced lyrics from Spotify")]
struct Args {
    /// Spotify URL or track/album/playlist ID
    #[arg()]
    url: Option<String>,

    /// Download directory
    #[arg(short, long, default_value = "downloads")]
    directory: String,

    /// Force download even if file exists
    #[arg(short, long)]
    force: bool,

    /// Your Spotify sp_dc cookie
    #[arg(long, env = "SPOTIFY_SP_DC")]
    sp_dc: Option<String>,
}

fn extract_id_from_url(url: &str) -> Option<(String, String)> {
    let re = Regex::new(r"spotify\.com/(track|album|playlist)/([a-zA-Z0-9]+)").ok()?;
    let caps = re.captures(url)?;
    let type_ = caps.get(1)?.as_str().to_string();
    let id = caps.get(2)?.as_str().to_string();
    Some((type_, id))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Get sp_dc from args or prompt
    let sp_dc = if let Some(cookie) = args.sp_dc {
        cookie
    } else {
        print!("Enter your sp_dc cookie: ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        input.trim().to_string()
    };

    if sp_dc.is_empty() {
        eprintln!("Error: sp_dc cookie is required. Set SPOTIFY_SP_DC env var or use --sp-dc");
        std::process::exit(1);
    }

    // Create client
    println!("Connecting to Spotify...");
    let client = Syrics::new(&sp_dc).await?;

    // Get user info
    let (name, country) = client.get_user().await?;
    println!("Logged in as: {} ({})\n", name, country);

    // Get URL from args or prompt
    let url = if let Some(u) = args.url {
        u
    } else {
        print!("Enter Spotify URL: ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        input.trim().to_string()
    };

    // Create download directory
    fs::create_dir_all(&args.directory)?;

    // Process the URL
    if let Some((type_, id)) = extract_id_from_url(&url) {
        match type_.as_str() {
            "track" => {
                download_track(&client, &id, &args.directory, args.force).await?;
            }
            "album" => {
                let album = client.get_album(&id).await?;
                println!("Album: {} by {}", album.name, album.artists);
                println!("Tracks: {}\n", album.total_tracks);

                let track_ids = client.get_album_track_ids(&id).await?;
                download_tracks(&client, &track_ids, &args.directory, args.force).await?;
            }
            "playlist" => {
                let playlist = client.get_playlist(&id).await?;
                println!("Playlist: {} by {}", playlist.name, playlist.owner);
                println!("Tracks: {}\n", playlist.total_tracks);

                let track_ids = client.get_playlist_track_ids(&id).await?;
                download_tracks(&client, &track_ids, &args.directory, args.force).await?;
            }
            _ => {
                eprintln!("Unsupported URL type: {}", type_);
            }
        }
    } else {
        eprintln!("Invalid Spotify URL format");
    }

    Ok(())
}

async fn download_track(
    client: &Syrics,
    track_id: &str,
    directory: &str,
    force: bool,
) -> Result<(), SyricsError> {
    let track = client.get_track(track_id).await?;
    let filename = format!("{}/{} - {}.lrc", directory, track.artist, track.name);

    if Path::new(&filename).exists() && !force {
        println!("Skipping (exists): {}", track.name);
        return Ok(());
    }

    match client.get_lyrics(track_id).await {
        Ok(lyrics) => {
            let lrc = lyrics.to_lrc(&track);
            fs::write(&filename, lrc)?;
            println!("Downloaded: {}", track.name);
        }
        Err(SyricsError::LyricsNotFound) => {
            println!("No lyrics: {}", track.name);
        }
        Err(e) => return Err(e),
    }

    Ok(())
}

async fn download_tracks(
    client: &Syrics,
    track_ids: &[String],
    directory: &str,
    force: bool,
) -> Result<(), SyricsError> {
    let tracks = client.get_tracks(track_ids).await?;

    let pb = ProgressBar::new(tracks.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len}")
            .unwrap()
            .progress_chars("#>-"),
    );

    for track in tracks {
        pb.inc(1);

        let filename = format!(
            "{}/{:02}. {}.lrc",
            directory, track.track_number, track.name
        );

        if Path::new(&filename).exists() && !force {
            continue;
        }

        match client.get_lyrics(&track.id).await {
            Ok(lyrics) => {
                let lrc = lyrics.to_lrc(&track);
                fs::write(&filename, lrc)?;
            }
            Err(SyricsError::LyricsNotFound) => {
                // Skip tracks without lyrics
            }
            Err(e) => {
                pb.finish();
                return Err(e);
            }
        }
    }

    pb.finish_with_message("Done!");
    Ok(())
}
