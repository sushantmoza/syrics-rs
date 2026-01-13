//! Simple example showing basic library usage.
//!
//! Run with: cargo run --example simple -- TRACK_ID
//! 
//! Set SPOTIFY_SP_DC in .env file or as environment variable.

use syrics::Syrics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file if present
    dotenvy::dotenv().ok();
    
    let args: Vec<String> = std::env::args().collect();
    
    // Get sp_dc from environment
    let sp_dc = std::env::var("SPOTIFY_SP_DC").unwrap_or_default();
    
    if sp_dc.is_empty() {
        eprintln!("Error: SPOTIFY_SP_DC not set!");
        eprintln!("\nSet it in .env file or as environment variable:");
        eprintln!("  echo SPOTIFY_SP_DC=your_cookie > .env");
        std::process::exit(1);
    }
    
    let track_id = if args.len() >= 2 {
        args[1].clone()
    } else {
        eprintln!("Usage: cargo run --example simple -- <track_id>");
        eprintln!("\nExample:");
        eprintln!("  cargo run --example simple -- 3n3Ppam7vgaVa1iaRUc9Lp");
        std::process::exit(1);
    };

    // Create client with sp_dc cookie
    println!("Connecting to Spotify...");
    let client = Syrics::new(&sp_dc).await?;
    println!("✓ Connected!\n");

    // Skip get_user (can be rate limited), go directly to lyrics
    println!("Fetching lyrics for track: {}", track_id);

    // Get lyrics
    match client.get_lyrics(&track_id).await {
        Ok(lyrics) => {
            if lyrics.lyrics.is_synced() {
                println!("\nSynced Lyrics:");
            } else {
                println!("\nPlain Lyrics:");
            }
            println!("{}", lyrics.to_plain_text());
        }
        Err(syrics::SyricsError::LyricsNotFound) => {
            println!("No lyrics available for this track.");
        }
        Err(e) => {
            eprintln!("Error: {:?}", e);
            return Err(e.into());
        }
    }

    Ok(())
}
