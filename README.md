# 🌌 VortexPlayer

> **High-Quality, Modern Media Player built with Rust, egui, and libmpv / Direct3D 11.**  
> Blazing fast performance, native HDR10/HLG color accuracy, 18-band audio DSP, pixel shader studio, and seamless Windows 10/11 integration with zero bloatware or telemetry.

<p align="center">
  <img src="assets/icon.png" width="128" alt="VortexPlayer Logo">
</p>

<p align="center">
  <a href="https://github.com/sidhantjohnaind/VortexPlayer/releases"><img src="https://img.shields.io/github/v/release/sidhantjohnaind/VortexPlayer?color=goldenrod&style=for-the-badge" alt="Release"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-2024%20edition-orange?style=for-the-badge&logo=rust" alt="Rust"></a>
  <a href="https://github.com/sidhantjohnaind/VortexPlayer"><img src="https://img.shields.io/badge/arch-x86__64%20%7C%20ARM64%20%7C%20RISC--V-purple?style=for-the-badge" alt="Architectures"></a>
  <a href="https://github.com/sidhantjohnaind/VortexPlayer"><img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue?style=for-the-badge" alt="Platform"></a>
  <a href="https://github.com/sidhantjohnaind/VortexPlayer/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-green?style=for-the-badge" alt="License"></a>
</p>

---

## ✨ What's New in v1.3.2+
- **AI Audio Dubbing & Subtitle Studio** *(Audio / Subtitles menu)*:
  - **Audio Track Extraction (`libmpv`)**: Extract any audio track from MKV/MP4/media files directly via bundled `libmpv` (no external `ffmpeg` required).
  - **Speech-to-Subtitle & Translation**: Transcribe spoken dialogue (e.g. Japanese) to timestamped `.srt` via Local Whisper (`whisper-cli` / `faster-whisper`) or Cloud Whisper API (Groq / OpenAI), or start from existing subtitles, and batch-translate into English, Hindi, Spanish, and 10+ other languages.
  - **Built-in Rust Neural Text-to-Audio & Background Ducking**: Synthesize natural neural speech (`msedge-tts` in pure Rust, OS-independent across Windows/Linux/macOS, with offline Windows SAPI5 fallback), auto-fit cue timing, **mix dubbed dialogue with ducked original background audio/music**, and auto-load both the `.srt` and `.dub.wav` tracks into VortexPlayer.
  - **Standalone Text-to-Audio Converter Tab**: Paste any text, optionally translate it first, pick a neural voice & rate, and generate/play natural `.mp3` / `.wav` audio.
- **Per-File External Track Persistence & Instant Selection**: Dragged or loaded external audio and subtitle files activate immediately, are saved per video, and auto-reload when you reopen the file.
- **Millisecond (`ms`) Audio & Subtitle Sync with Total + Delta OSD**: Standardized `±100 ms` and `±500 ms` steps across shortcuts (`Shift+D`/`F`, `Shift+Alt+D`/`F`, `.`/`,`, `[`/`]`), context menu, and Control Panel, with cumulative `libmpv` tracking and OSD toasts showing both total offset and step delta in `ms`.
- **Redesigned Vortex Disc & Per-File-Type Icons**: New cyan-indigo Vortex swirl app icon plus distinct embedded Windows shell icons for Video, Audio, and Playlist file types.
- **Silent Windows Background Execution**: All helper calls use `CREATE_NO_WINDOW` so external PowerShell/CMD windows never pop up.

## ✨ What's New in v1.3.1
- **On-the-Fly Whole-Subtitle Translator & Converter**: Translate or convert entire subtitle tracks (`.srt`, `.vtt`, `.ass`, `.ssa`, `.smi`, or embedded MKV/MP4 tracks via `ffmpeg`) into **`.srt`**, **`.vtt`**, or tag-safe **`.ass`** (preserving `[V4+ Styles]`, timestamps, drawings, and `{...}` override tags) and hot-load immediately as primary or secondary subtitles.
- **Interactive Subtitle Word Lookup, Define & Translate HUD (`Shift+W`)**: Click or hover individual subtitle words for instant dictionary definitions, phonetics, synonyms, phrase building, and multi-language translation.
- **Hindi / Indic & Multilingual Font Fallback**: Lazy Devanagari/Indic (`Nirmala` / `NotoSansDevanagari`) and CJK fallback rendering across translation HUDs and subtitle previews.
- **1-Click Picture-in-Picture (PiP) Mode (`Alt+P`)**: Floating borderless mini-player with hover transport controls, mini seekbar, and a 1-click PiP button on the bottom control bar.
- **Preferences & Menu Polish**: Instant center-free Preferences opening, bounded scrollable sidebar/footer layout, and `Select Audio Stream` pinned at the top of the `Audio` menu.

## ✨ What's New in v1.3.0
- **Modern Preferences Redesign (`F5`)**: Unified header with search & quick profiles, collapsible left navigation rail, and 14-skin adaptive theming.
- **Desktop Integration**: Single-instance JSON-RPC IPC (`--new-instance` supported), Windows Notification Tray menu, per-user HKCU file associations, and Discord Rich Presence.
- **Custom Shortcuts Studio**: Rebind keyboard shortcuts with conflict detection.
- **Playlist & Playback Upgrades**: Smart filter presets, drag-and-drop reordering, Play Next queue, secondary subtitle selector, external audio track loading, and ReplayGain preamp.
- **yt-dlp Streaming Enhancements**: Format quality probe, cookies authentication, and SponsorBlock chapter marking.

---

## ⚡ One-Click Installation

Install VortexPlayer instantly without manual extraction or setup:

### 🪟 Windows (PowerShell)
Run in PowerShell:
```powershell
irm https://raw.githubusercontent.com/sidhantjohnaind/VortexPlayer/main/install.ps1 | iex
```
*Or double-click [`install.bat`](install.bat) directly in Windows Explorer.*

### 🐧 Linux & 🍎 macOS
Run in your terminal:
```bash
curl -fsSL https://raw.githubusercontent.com/sidhantjohnaind/VortexPlayer/main/install.sh | bash
```

---

## 📸 Screenshots & Showcase

### 🎬 Cinema Video Playback & Real-Time HDR
![VortexPlayer Video Playback](assets/screenshots/video_playback.png)
*Ultra-smooth video rendering with Direct3D 11 hardware decoding (`d3d11va`), multi-format audio codec badges (`HEVC`, `FLAC 5.1`), chapter navigation markers, and sleek floating controls.*

---

### 🎵 High-Fidelity Music Player & Ambient Canvas
![VortexPlayer Music Playback](assets/screenshots/music_playback.png)
*Audio playback mode featuring dynamic ambient glow, pure-Rust embedded album art extractor, instant codec statistics (`FLAC 24-bit / 48kHz`), and clean titlebar controls.*

---

### 🌌 Minimalist Startup & Quick-Resume Dashboard
![VortexPlayer Landing Page](assets/screenshots/landing_page.png)
*Clean dark landing interface with recently played tracks, instant resume playback percentages, stream URL opener, and drag-and-drop file support.*

---

### 🎛️ Real-Time 5.1 Audio Meter & Hardware Diagnostics
| 5.1 Surround DSP & Audio Meters | Comprehensive Stream MediaInfo |
| :---: | :---: |
| ![Playback Diagnostics](assets/screenshots/playback_info_audio_meter.png) | ![MediaInfo Stream Inspector](assets/screenshots/file_mediainfo.png) |
| *Real-time decibel meter for 5.1 channels (L, R, C, LFE, SL, SR) and GPU/WASAPI sync diagnostics* | *Deep format analysis (HEVC 10-bit, audio channels, bitrates, container metadata)* |

---

### ⚡ Deep Context Menu & Power-User Controls
<p align="center">
  <img src="assets/screenshots/context_menu.png" alt="Context Menu" width="480">
</p>

---

## 📊 Classic Players vs. VortexPlayer Feature Comparison

VortexPlayer elevates the deep power-user feature set of traditional desktop media players within a modern, memory-safe Rust architecture.

### 1. 🎬 Video Rendering & Processing
| Feature | Classic Players | VortexPlayer (Rust) |
| :--- | :---: | :---: |
| **Hardware Acceleration** | DXVA2, D3D11, CUDA, QuickSync | **D3D11VA, DXVA2, NVDEC, VAAPI** |
| **HDR10 & HLG Passthrough** | Direct3D 9/11 HDR | **Direct3D 11 10/12-bit BT.2020 Passthrough** |
| **HDR-to-SDR Tone Mapping** | Built-in pixel shaders / MadVR | **BT.2446a, Spline, Mobius, Reinhard, Hable** |
| **Interactive HDR Control Badge** | Context Menu | **Interactive Bottom Dashboard Golden HDR Badge** |
| **Motion Interpolation (60/144 fps)** | AviSynth / VapourSynth / SVP | **Display-Resample Oversampling Engine** |
| **Pixel Shaders & Studio** | Custom HLSL / GLSL scripts | **In-app Live Shader Studio (`Ctrl+Alt+S`)** |
| **360° VR Spherical Video** | Mouse pan & zoom VR mode | **360° Equirectangular Panoramic VR Mode** |
| **Split Multi-part Video Stitching** | Auto-chains `.part1`, `.001` files | **Auto-detect & Multi-part File Stitching** |
| **Split A/B Video Compare** | Split screen / side-by-side | **Split A/B Compare Slider Tool** |
| **Anime4K & Super-Resolution** | External HLSL filters | **Anime4K Upscaling & Super-Resolution** |

### 2. 🔊 Audio & DSP Engine
| Feature | Classic Players | VortexPlayer (Rust) |
| :--- | :---: | :---: |
| **Equalizer** | 10-band graphic EQ | **18-band High-Precision Parametric EQ** |
| **Channel Configurations** | 1.0 to 7.1 + Auto Passthrough | **1.0, 2.0, 2.1, 3.0, 4.0, 5.0, 5.1, 6.1, 7.1, Same as input** |
| **Dolby & Headphone Virtualization** | Dolby Pro Logic II, Bauer bs2b | **Dolby PL II, Bauer bs2b, HRTF 3D Sofalizer** |
| **Spatial 3D Reverb Simulator** | Freeverb presets (Living Room, Hall) | **Living Room, Concert Hall, Cathedral, Arena** |
| **HDMI / SPDIF Bitstream Passthrough**| TrueHD, Atmos, DTS-HD MA | **Lossless Bitstream HDMI / SPDIF Passthrough** |
| **Audio Normalization** | Volume Normalizer / AGC | **EBU R128 `dynaudnorm` Dynamic Normalizer** |
| **Real-time Audio Visualizer** | Waveform, FFT Bars, VU meters | **LED Matrix, FFT Spectrum, Oscilloscope** |

### 3. 💬 Subtitles & Language Tools
| Feature | Classic Players | VortexPlayer (Rust) |
| :--- | :---: | :---: |
| **Dual Simultaneous Subtitles** | Primary + Secondary subtitle tracks | **Dual Track Subtitle Overlay** |
| **3D Subtitle Z-Depth Parallax** | Z-axis depth displacement | **Flat, Close (+1), Medium (+2), Far (+3)** |
| **Live Word Lookup & TTS** | Bing/Google Translate, SAPI5 TTS | **Instant Dictionary Lookup (`Shift+W`) + Pure-Rust Neural TTS** |
| **AI Audio Dubbing & Speech-to-Sub** | External CLI scripts | **Built-in Audio Extract + Whisper STT + Translate + Neural Dubbing w/ BG Ducking** |
| **Online Subtitle Downloader** | OpenSubtitles API integration | **Built-in OpenSubtitles Downloader** |
| **Supported Formats** | ASS, SSA, SRT, VTT, SMI, PGS, SUP | **Full ASS/SSA (libass), SRT, VTT, SMI, PGS** |
| **Language & Track Priority** | Static language dropdown | **Multi-tier ISO Sequence (alang/slang), Surround Preference, Commentary & SDH Filters** |
| **Styling & Typography** | Font, size, outline, vertical position | **Custom typography, outline, color, position** |

### 4. 📹 Capture, Recording & Broadcast
| Feature | Classic Players | VortexPlayer (Rust) |
| :--- | :---: | :---: |
| **GIF & WebP Animated Maker** | Create GIF from video selection | **A-B Region GIF, WebP & Lossless MP4 Cut (`Ctrl+G`)** |
| **DirectShow Device Input** | Webcam, HDMI capture cards | **Webcam & HDMI Capture Card Passthrough (`Ctrl+W`)** |
| **Live RTMP Broadcast** | Stream playback to Twitch / YouTube | **FFmpeg Live RTMP Broadcast Studio (`Ctrl+B`)** |
| **Thumbnail Contact Sheets** | Grid thumbnail sheet generator | **Customizable Thumbnail Sheet Generator** |
| **Continuous Burst Snapshot** | Capture frames at intervals | **High-speed Burst Capture Engine** |

### 5. 🪟 Windows OS Integration & Control
| Feature | Classic Players | VortexPlayer (Rust) |
| :--- | :---: | :---: |
| **System Media Transport Controls (SMTC)** | Windows 10/11 Lock screen & Flyout | **Native Windows SMTC & Media Keys** |
| **Taskbar Progress Indicator** | Green / Yellow taskbar fill | **Windows `ITaskbarList3` Real-time Progress Bar** |
| **Mouse Gestures** | Customizable directional mouse swipes | **8-direction customizable gesture tracker** |
| **Gamepad & Controller Input** | Xbox / DirectInput controller mapping | **Full Gamepad Controller Mapping Engine** |
| **Web Remote Control** | Web-based smartphone control | **Built-in HTTP Web Remote Control Server** |
| **File Association Manager** | Associates video/audio file types | **Direct Windows Registry Association Manager** |

---

## 🚀 Key Highlights

* **Pure Rust Performance**: Zero bloat, instant startup, zero background telemetry.
* **7.1 Surround Per-Channel EQ Studio (`Ctrl+Shift+7`)**: Independent 10-band octave equalization across all 8 surround channels (`FL`, `FR`, `FC`, `LFE`, `SL`, `SR`, `BL`, `BR`) with stereo pair linking and cinema presets.
* **Multi-Mode Audio Visualizer Suite (`Ctrl+Shift+V`)**: Real-time 64-band FFT Spectrum Analyzer, phosphor Oscilloscope, stereo Vectorscope Lissajous phase correlation, and EBU R128 LUFS loudness meter.
* **Smart Sleep Timer & Power Control (`Ctrl+Shift+Z`)**: Configurable countdown timer with sleep, hibernate, shutdown, and playlist-end triggers.
* **In-App Auto-Update Checker (`Ctrl+Shift+U`)**: Asynchronous GitHub Releases checking with integrated changelog viewer and direct download.
* **Native D3D11 HDR Engine**: Output uncompressed 10-bit/12-bit BT.2020 HDR to HDR monitors or dynamic ITU-R BT.2446a tone-mapping to SDR monitors.
* **System Media Transport Controls (SMTC)**: Control playback from the Windows 11 lock screen, action center flyout, and hardware keyboard media keys.
* **18-Band Parametric Audio DSP**: Studio-grade EQ, Bauer binaural crossfeed (bs2b), HRTF 3D audio, and HDMI bitstream passthrough.
* **Pixel Shader Studio**: Live GLSL / HLSL code editor with instant compile and real-time viewport preview.
* **Lossless Clip & GIF Studio**: Export A-B loops to animated GIF, WebP, or lossless stream-copied MP4 cuts.

---

## ⌨️ Shortcut Cheat Sheet

| Shortcut | Action |
| :--- | :--- |
| `Space` | Play / Pause |
| `Left` / `Right` | Seek 5s backward / forward |
| `Up` / `Down` | Volume control (up to 200% soft-boost) |
| `F` / `Enter` | Toggle Fullscreen |
| `Alt + P` | Toggle 1-Click Picture-in-Picture (PiP) |
| `Shift + W` | Subtitle Word Lookup, Define & Translate HUD |
| `Shift + D` / `Shift + F` | Audio Sync `-100 ms` / `+100 ms` |
| `Shift + Alt + D` / `Shift + Alt + F` | Audio Sync `-500 ms` / `+500 ms` |
| `.` / `,` | Subtitle Sync `-500 ms` / `+500 ms` (`Shift+>` / `Shift+<` for `±100 ms`) |
| `Ctrl + O` | Open Media File |
| `Ctrl + U` | Open Network Stream URL |
| `Ctrl + Shift + 7` | **7.1 Surround Per-Channel Equalizer Studio** |
| `Ctrl + Shift + V` | **Audio Visualizer Suite Overlay (FFT/Scope/Phase/LUFS)** |
| `Ctrl + Shift + Z` | **Sleep Timer & PC Power Actions Dialog** |
| `Ctrl + Shift + U` | **Check for Updates Dialog** |
| `Ctrl + G` | Open Animated GIF & Clip Trimmer Studio |
| `Ctrl + W` | Open DirectShow Webcam / HDMI Capture Card |
| `Ctrl + B` | Open Live RTMP Broadcast Studio |
| `Ctrl + Alt + S` | Open Pixel Shader Studio |
| `F5` | Open Preferences Dialog |
| `F6` | Open Control Center |
| `F7` | Toggle Playlist Panel |
| `Tab` | Toggle OSD Telemetry Diagnostics |
| `[` / `]` | Set A-B Loop Start / End Point |
| `\` | Clear A-B Loop |

---

## 🛠️ Building & Running

### Requirements
* Rust 1.80+ (MSVC toolchain on Windows, Xcode Command Line Tools on macOS)
* `libmpv-2.dll` (automatically bundled in Windows x64 CI releases)

#### macOS

```bash
# 1. Install the Xcode command line tools (C compiler + SDK headers)
xcode-select --install

# 2. Install libmpv through Homebrew (Apple Silicon or Intel paths are auto-detected)
brew install mpv

# 3. Build and run
cargo build --release --target aarch64-apple-darwin   # Apple Silicon
# cargo build --release --target x86_64-apple-darwin  # Intel
cargo run --release
```

VortexPlayer looks for `libmpv.dylib` in `/opt/homebrew/lib` (Apple Silicon),
`/usr/local/lib` (Intel), next to the executable, and in `../Frameworks`.

The downloadable `.app` is ad-hoc signed but not notarized. If macOS blocks the
first launch, right-click the app and choose **Open**, or run:

```bash
xattr -dr com.apple.quarantine /Applications/VortexPlayer.app
```

`install.sh` already clears this flag automatically after copying the bundle.

```bash
# Build release executable
cargo build --release

# Run VortexPlayer
cargo run --release
```

> **Platform notes:** Windows-specific desktop integration (system tray, global
> hotkeys, taskbar controls, media session/thumbnail toolbars, and file-association
> registration) is unavailable on macOS/Linux. Use the in-app controls instead;
> macOS file associations are owned by the app bundle's `Info.plist`.

---

## 📄 License
Licensed under the MIT License.
