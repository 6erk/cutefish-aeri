<div align="center">

<img src="assets/icon/icon.png" alt="Aeri app icon" width="128">

# Aeri

YouTube Music in a fast, native desktop app, with a Cutefish theme made to match Cutefish Desktop.

</div>

- [Features](#features)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Build from source](#build-from-source)
- [Credits and license](#credits-and-license)

<img src="screenshots/aeri-home.png" alt="Aeri Home page in the Cutefish theme" width="920">

Aeri is a YouTube Music player written in Rust with egui and rodio. It draws its own interface instead of running a website in a hidden browser, so it starts fast, plays with a small memory footprint and feels native. It was called ytm-rs; the repository, the command and some file names still use that name.

This is the **Cutefish fork** of Aeri, made as part of [Cuterfish](https://github.com/6erk/cuterfish). It brings the Cutefish look as its own theme: a clean charcoal or pale sidebar, round glass window buttons, Cutefish icons, Home, Songs, Albums, Artists, Liked songs and History rows, rounded cards, blue Play pills, a floating pill player bar, and Now playing with a Lyrics / Up next pill. It comes in dark and light, and follows the Cutefish desktop's dark and light mode.

## Features

- 🎧 **Native and light** - Rust, egui and rodio. No Electron and no embedded web browser; around 130 MB of memory while playing.
- 🎨 **Cutefish theme** - Cutefish preset with floating sidebar or rail, Cutefish icons and glass window buttons, in dark and light. More themes can be installed from the theme marketplace or built by hand.
- 🏠 **Home and Explore** - Listen again, Quick picks, My Supermix, Discover Mix and mood filters. Explore new releases, charts, and search songs, albums, artists and playlists. Paste a YouTube Music, YouTube or Spotify link to play it.
- 📚 **Your library** - Liked songs, saved albums and playlists, history, uploads and podcasts. Upload your own songs from the Uploads tab or by dropping files on the window, edit your own playlists with your own cover, and reorder the queue and playlists by dragging songs.
- ▶️ **Playback** - Queue, song radio, shuffle, Smart shuffle, repeat, autoplay, gapless playback and crossfade. A-B repeat, sleep timer and skip silence from the seek bar.
- 🎚️ **Sound** - Volume normalization, a 10-band equalizer with presets, pitch-preserving playback speed, transpose, and your own audio sources, lossless included.
- 📺 **Songs, not music videos** - Music videos play as their album recording, or as the video itself in Now playing. SponsorBlock skips non-music parts, and explicit songs can be hidden.
- ⬇️ **Downloads** - Save songs as tagged `.m4a` or `.opus` files with cover art and timed lyrics, or convert to MP3. Downloaded albums, playlists and songs play offline.
- 📝 **Lyrics and Now playing** - Synced lyrics, Up next, comments, the mini player strip or corner pill, and system-wide media shortcuts and volume keys.
- 🎤 **Recognize song** - The headphones button in search finds the song playing in another app.
- 🔄 **Updates** - Background updates with release notes for installed and portable builds, with an optional Nightly channel.

<img src="screenshots/aeri-rail.png" alt="Aeri with the Cutefish rail sidebar" width="920">

## Screenshots

<p align="center">
  <img src="screenshots/aeri-home.png" alt="Aeri Home in the Cutefish theme" width="49%">
  <img src="screenshots/aeri-rail.png" alt="Aeri with the floating Cutefish rail" width="49%">
</p>

## Installation

Aeri is the music app of the [Cuterfish desktop](https://github.com/6erk/cuterfish). Install it with the `cutefish-aeri` feature:

```sh
git clone https://github.com/6erk/cuterfish.git
cd cuterfish
./install.sh --features cutefish-aeri
```

The feature looks for a local checkout (`../cutefish-aeri` or `$CUTEFISH_AERI_SRC`), clones [6erk/cutefish-aeri](https://github.com/6erk/cutefish-aeri) when needed, builds with `cargo build --release`, and installs `/usr/local/bin/cutefish-aeri` with its menu entry and icon. It needs Rust (`cargo`) and the Linux development libraries of Aeri (GTK 3, OpenSSL, MPV).

## Build from source

You need the [Rust toolchain](https://rustup.rs/).

```sh
git clone https://github.com/6erk/cutefish-aeri.git
cd cutefish-aeri
```

On Debian or Ubuntu, install the build dependencies first:

```sh
sudo apt install build-essential pkg-config perl libasound2-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev
cargo build --release
```

The app is at `target/release/ytm-rs` (the Cuterfish feature installs it as `cutefish-aeri`). For normal use, sign in to YouTube Music in the app when it starts.

## Credits and license

Aeri is a fork of [grapedjuice/aeri](https://github.com/grapedjuice/aeri) (formerly ytm-rs), licensed under GPL-3.0. All credit for the original player goes to its authors and contributors. The Cutefish fork adds the Cutefish theme, Cutefish window buttons and icons, and is maintained as part of [Cuterfish](https://github.com/6erk/cuterfish).

License: GPL-3.0, see [LICENSE](LICENSE).
