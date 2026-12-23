<p align="center"><img src="docs/screenshots/icon.png" width="96" alt=""></p>
<h1 align="center">Croon</h1>
<p align="center">A desktop player for YouTube Music on Windows, so your music doesn't live in a browser tab.</p>
<p align="center"><a href="../../releases/latest"><b>Download for Windows 11</b></a> &nbsp;|&nbsp; <a href="LEEME.md">Leer en español</a></p>

![Croon playing a song, with synced lyrics running along the bottom](docs/screenshots/main.png)

## Why

Listening to YouTube Music on a PC usually means keeping a browser open all day: a tab you lose among the others, media keys that control the wrong thing, and a whole browser in memory just for one page.

Croon gives your music its own window. It plays the official YouTube Music site with your own account, and adds what a desktop player should have. The installer is about 2.5 MB.

**It is not magic, though.** YouTube Music is a web page and needs a web engine. Croon uses WebView2, which Windows 11 already includes, instead of bundling its own copy as Electron apps do. On the PC where it is developed it takes about 400 MB when open and 450–550 MB while playing. Nearly all of that is the YouTube Music page; Croon's own process uses about 5 MB. What you save is having the rest of a browser open.

![Four of the eight themes: Wine, Cloud, Concrete and Lemonade](docs/screenshots/themes.png)

## What it does

- **Synced lyrics** that flow above the controls, or in full in their own view. Off until you turn them on.
- **A timeline shaped by the song:** it gets thicker where the singing is faster.
- **Eight color themes,** dark and light, one of them high contrast. They change Croon, its title bar and the YouTube Music page at once, without interrupting the music.
- **Mini player:** a small window that can stay on top, with a queue that unfolds.
- **Windows integration:** media keys, playback buttons on the taskbar preview, and global shortcuts you can change or remove.
- **An icon next to the clock,** if you want it: closing the window leaves Croon there. Click to open it, right-click for the playback controls and to quit. Off until you turn it on.
- **Sleep timer:** 15, 30, 45, 60 or 90 minutes, or when the song ends. If an ad is playing, it waits for the ad to finish.
- **Picks up where you left off:** when you open Croon, your last song is there at the point where it stopped. It doesn't start by itself.
- **Mute** with a button or the M key, except during ads.
- **Real audio quality:** the bitrate YouTube reports for the song that is playing.
- **Song instead of video** when there is a choice (Premium).
- **Downloads:** a button shows whether the song is downloaded, and downloads or removes it. Croon also shows the progress of YouTube Music's own offline downloads (Premium).
- **Local history** that stays on your computer, with search and your most played songs of the month and of all time.
- **Its own sound source,** so OBS can capture only Croon.
- **English and Spanish:** English by default. Change it under **Settings > Language / Idioma**; it applies at once, without interrupting the music.
- **Signed updates:** Croon tells you when there is a new version and installs it only if you say so.

| Lyrics | Mini player | Mini player with queue |
| --- | --- | --- |
| ![Lyrics view](docs/screenshots/lyrics.png) | ![Mini player](docs/screenshots/mini.png) | ![Mini player with the queue open](docs/screenshots/mini-queue.png) |

The mini player is shown with a Premium account. With a free account, YouTube Music's own player stays on screen.

The Spanish is Latin American. The YouTube Music page itself uses the language of your YouTube settings, not Croon's.

## Install

1. Download `Croon-x.y.z-instalador.exe` from the [latest release](../../releases/latest). It doesn't need administrator rights.
2. The installer has no paid code-signing certificate, so Windows may show "Windows protected your PC". If you trust this project, choose **More info** and then **Run anyway**.
3. Open Croon and sign in on Google's own page.

You need Windows 11 (64-bit). It works with a free account, with Premium, or signed out.

## What it won't do

- **Block, skip, mute or cover ads.** With a free account ads play in full, with YouTube Music's own player on screen.
- **Download or extract audio.** Downloads are the official ones and only play inside Croon.
- **Read your password.** You sign in on Google's page.

## Privacy

Croon has no server, no telemetry and no account of its own. Besides YouTube Music and Google, it contacts:

| Service | When | What it receives |
| --- | --- | --- |
| [LRCLIB](https://lrclib.net) | Only with lyrics turned on | Title, artist, album and duration of the song |
| GitHub | Once a day, or when you ask. Can be turned off | A request for the latest version, nothing about you or your music |

Like any website, both can see your IP address. History, the last song, lyrics, settings and your session are stored in `%LOCALAPPDATA%\Croon`.

## Known limits

- If YouTube changes its page, Croon's controls may stop working until there is an update. The page itself keeps working.
- Some songs have no lyrics on LRCLIB.
- It has not been tested at display scaling other than 100%.

## Build it yourself

You need [Rust](https://rustup.rs) with the MSVC toolchain. The version is pinned in `rust-toolchain.toml`.

```powershell
cargo run                                                               # run it
cargo test --workspace                                                  # Rust tests
powershell -ExecutionPolicy Bypass -File web\pruebas\probar.ps1         # interface tests, in headless Edge
powershell -ExecutionPolicy Bypass -File scripts\empaquetar.ps1         # build the installer into dist\
```

| Folder | What is inside |
| --- | --- |
| `crates/croon-core` | Rules and data: ads, plan, lyrics, history, sleep timer, settings, themes, updates. No window, no network |
| `crates/croon-app` | The Windows app |
| `web/ui` | Croon's interface |
| `web/bridge` | The script that talks to the official page, and the styles it gives it |
| `packaging`, `scripts` | Installer and release tools |

Code comments are in Spanish.

## License

Croon's code is under the [MIT License](LICENSE). The software it includes keeps its own licenses; the installer adds them in `AVISOS-DE-TERCEROS.txt`.

## Not affiliated

Croon is an unofficial project. It is not affiliated with, endorsed by or connected to Google or YouTube. YouTube Music is a trademark of Google LLC. Album art in the screenshots belongs to its owners.

Fonts: Mona Sans and Oleo Script, both under the SIL Open Font License.
