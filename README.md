# Syrics-rs

A Rust port of [syrics](https://github.com/akashrchandran/syrics) - the Python library for fetching synced lyrics from Spotify.

---

## Attribution & License

This project is a **complete Rust rewrite** of [syrics](https://github.com/akashrchandran/syrics), originally created by [Akash R Chandran](https://github.com/akashrchandran).

### License: GPL-3.0

This project is licensed under the **GNU General Public License v3.0** (GPL-3.0), the same license as the original Python library.

- ✅ You **must** release any modifications under GPL-3.0
- ✅ You **must** keep all copyright and license notices
- ✅ You **must** make source code available if you distribute binaries
- ❌ You **cannot** use a more restrictive or permissive license without permission

See the [LICENSE](LICENSE) file for the full license text.

### Credits

- **Original Author:** [Akash R Chandran (@akashrchandran)](https://github.com/akashrchandran)
- **Original Project:** [akashrchandran/syrics](https://github.com/akashrchandran/syrics)
- **TOTP Implementation:** Based on [xyloflake/spot-secrets-go](https://github.com/xyloflake/spot-secrets-go)

---

## Why Rust?

| Feature | Python (syrics) | Rust (syrics-rs) |
|---------|-----------------|------------------|
| **Performance** | Interpreted, slower | Compiled, ~10-50x faster |
| **Memory** | Higher memory usage | Minimal memory footprint |
| **Binary Size** | Requires Python runtime | Single ~4MB executable |
| **Deployment** | Need Python + pip + dependencies | Just copy the binary |
| **Type Safety** | Runtime errors possible | Compile-time guarantees |
| **Async** | Requires asyncio setup | Native async/await |
| **Integration** | Python-only apps | FFI to any language, WASM support |

### When to Use Rust Version

- **Embedded in other apps** - No Python dependency needed
- **CLI tools** - Fast startup, low memory
- **High-throughput services** - Handle thousands of requests efficiently  
- **WebAssembly** - Run in browsers
- **System integration** - Easy to embed in C/C++/Go/etc. apps

---

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
syrics = { git = "https://github.com/yourusername/syrics-rs" }
tokio = { version = "1", features = ["full"] }
```

---

## Quick Start

```rust
use syrics::Syrics;

#[tokio::main]
async fn main() -> Result<(), syrics::SyricsError> {
    let client = Syrics::new("your_sp_dc_cookie").await?;
    
    let lyrics = client.get_lyrics("3n3Ppam7vgaVa1iaRUc9Lp").await?;
    println!("{}", lyrics.to_plain_text());

    Ok(())
}
```

---

## Getting Your sp_dc Cookie

1. Open [open.spotify.com](https://open.spotify.com) and log in
2. Press `F12` to open Developer Tools
3. Go to **Application** → **Cookies** → `https://open.spotify.com`
4. Find `sp_dc` and copy its value (~200 characters)

> ⚠️ Keep your `sp_dc` cookie private - it provides access to your Spotify account!

---

## API Reference

### Initialize Client

```rust
let client = Syrics::new("sp_dc_cookie").await?;
```

### Get Lyrics

```rust
let lyrics = client.get_lyrics("track_id").await?;

// Plain text (just words)
println!("{}", lyrics.to_plain_text());

// Check if synced
if lyrics.lyrics.is_synced() {
    println!("Has timing data!");
}

// LRC format (with timestamps)
let track = client.get_track("track_id").await?;
println!("{}", lyrics.to_lrc(&track));
```

### Get Track Info

```rust
let track = client.get_track("track_id").await?;
println!("{} by {}", track.name, track.artist);
```

### Albums & Playlists

```rust
// Album
let album = client.get_album("album_id").await?;
let track_ids = client.get_album_track_ids("album_id").await?;

// Playlist
let playlist = client.get_playlist("playlist_id").await?;    
let track_ids = client.get_playlist_track_ids("playlist_id").await?;
```

---

## Examples

Create a `.env` file:
```
SPOTIFY_SP_DC=your_cookie_here
```

Run examples:
```bash
# Simple example
cargo run --example simple -- 3n3Ppam7vgaVa1iaRUc9Lp

# Full CLI
cargo run --example cli -- https://open.spotify.com/track/3n3Ppam7vgaVa1iaRUc9Lp
```

---

## Contributing

Contributions are welcome! Please ensure any contributions are also licensed under GPL-3.0.

---

## Disclaimer

This project is for educational purposes. Use responsibly and in accordance with Spotify's Terms of Service.
