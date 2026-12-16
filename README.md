# Voice to Text

Local push-to-talk voice transcription using OpenAI Whisper. Hold a key, speak,
and the text types into whatever app you're in.

[![Windows](https://img.shields.io/badge/Windows-11-blue?logo=windows)](https://github.com/powell-clark/voice-to-text/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Intel%20%26%20Apple%20Silicon-blue?logo=apple)](https://github.com/powell-clark/voice-to-text/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-Ubuntu%2022.04%20%7C%2024.04-orange?logo=linux)](https://github.com/powell-clark/voice-to-text/releases/latest)
[![CI](https://github.com/powell-clark/voice-to-text/actions/workflows/ci.yml/badge.svg)](https://github.com/powell-clark/voice-to-text/actions/workflows/ci.yml)

**100% offline. No cloud. No subscriptions. GPU-accelerated.**

---

## Install

**Windows 11** — download **`voice-to-text-installer.msi`** from the
[latest release](https://github.com/powell-clark/voice-to-text/releases/latest)
and run it. Installs to `C:\Program Files\Voice to Text\`.

**Linux (Ubuntu 22.04 / 24.04, x86-64)**
```bash
sudo add-apt-repository ppa:powellclark/voice-to-text
sudo apt update && sudo apt install voice-to-text
```

**macOS (Homebrew)**
```bash
brew install powell-clark/voice-to-text/voice-to-text
```
Builds from source with Metal acceleration, so the first install takes a few
minutes. Then start it with `vtt`. The tap is updated separately from each
release, so it can trail the latest release.

**macOS (binary)** — download the binary for your chip from the
[latest release](https://github.com/powell-clark/voice-to-text/releases/latest)
(**`vtt-macos-arm64`** for Apple Silicon, **`vtt-macos-intel`** for Intel), then
(on an Intel Mac, write `vtt-macos-intel` in all three places):
```bash
chmod +x vtt-macos-arm64 && xattr -d com.apple.quarantine vtt-macos-arm64 && ./vtt-macos-arm64
```
(A signed `.app` bundle is in progress.)

Then **hold Scroll Lock and speak.** A tray icon gives you model, language, and
settings.

---

## Updates

- **Linux** — `sudo apt update && sudo apt upgrade` installs a new release from
  the PPA.
- **Windows** — download and run a newer `voice-to-text-installer.msi`; it
  upgrades in place over the previous install (no manual uninstall needed).
  Settings and downloaded models are preserved.
- **macOS** — `brew upgrade voice-to-text` for a Homebrew install, once the tap
  has the new version; otherwise download a new binary and replace the old one.

The app also checks GitHub Releases for a newer version at launch and, if one
exists, adds an **"Update available: vX.Y.Z"** item to the tray menu linking to
the release page. This is informational only — nothing downloads or installs
automatically; you stay in control of when and how you update.

---

## Usage

Hold **Scroll Lock**, speak, release — the transcription types into the focused
app (Slack, terminal, VS Code, browser, anywhere). The tray/menu icon turns red
while recording and amber while transcribing.

Right-click the tray icon to pick a model, switch language, toggle logging, or
(Windows) enable **Start at login**.

---

## Features

- **Push-to-talk** — hold a key, speak, release. Text appears instantly.
- **100% offline** — no internet, no cloud, no tracking.
- **GPU-accelerated** — Vulkan on Windows/Linux (NVIDIA/AMD/Intel, no CUDA),
  Metal on macOS. In-process inference: the model loads once, then each press is
  sub-second.
- **Multiple models** — small → large-v3, balance speed vs accuracy.
- **99+ languages** — English-only mode (fastest) or multilingual auto-detect.
- **System tray** — configure model/language/hotkey without opening an app.

---

## Talking to Claude Code

Turn on **Press Enter after typing**, and optionally **Hands-free**, then
install `claude-speak`, which ships with the read-aloud tray app, to hear
replies. You speak, Claude Code gets the prompt, and its answer is read back.
Starting to speak cuts off whatever is being read.

Hands-free with speakers: the microphone hears Claude's voice. Voice-to-text
only cuts in for speech clearly louder than the speakers, but an
echo-cancelled input is much more reliable. On Ubuntu with PipeWire:

```bash
pactl load-module module-echo-cancel aec_method=webrtc source_name=echo_cancel_source sink_name=echo_cancel_sink
pactl set-default-source echo_cancel_source
pactl set-default-sink echo_cancel_sink
```

Check the pause length on your own speech with `vtt --turns recording.wav`.

---

## Configuration

Click the tray icon to adjust:

| Setting | Options | Default |
|---------|---------|---------|
| **Model** | small / medium / large-v3-turbo / large-v3 / parakeet-v3 | small |
| **Language** | English-only / Multilingual | English-only |
| **Hotkey** | Customisable recording key | Scroll Lock |
| **Initial prompt** | Free text (≤240 chars) to prime custom vocab | (empty) |
| **Press Enter after typing** | On / Off — sends each dictation, for chat boxes and terminal prompts such as Claude Code | Off |
| **Hands-free** | On / Off — listen all the time, type when you pause; the hotkey still works | Off |
| **Turn pause** | `turn_pause_ms` in settings.conf, 300–5000 ms of silence that ends a hands-free turn | 900 |
| **Logging** | On / Off (daily log files) | On |

| Model | Size | Speed | Use case |
|-------|------|-------|----------|
| **small.en / small** | 466 MB | ⚡⚡⚡⚡ | Recommended — best balance |
| **medium.en / medium** | 1.4 GB | ⚡⚡⚡ | Higher accuracy, slower |
| **large-v3-turbo** | 1.5 GB | ⚡⚡⚡⚡ | Large accuracy at small speed (multilingual) |
| **large-v3** | 2.9 GB | ⚡⚡ | Maximum accuracy (multilingual) |
| **parakeet-v3** | 638 MB | ⚡⚡⚡⚡ | NVIDIA Parakeet, a second engine: 25 European languages, detected automatically |

Whisper models download on first selection from `ggerganov/whisper.cpp`.
Start with **small** in **English-only** mode.

**Parakeet** is a different kind of model from Whisper, run by the same
whisper.cpp library. Choosing **parakeet-v3** switches engine; choosing any
other model switches back. It ignores the initial prompt and the language
setting (it detects the language itself); your corrections still apply. The
model is [Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)
by NVIDIA, licensed [CC-BY-4.0](https://creativecommons.org/licenses/by/4.0/),
downloaded on first selection as the
[ggml-org conversion](https://huggingface.co/ggml-org/parakeet-GGUF).

---

## Archiving your recordings

**Off by default. It saves your voice and your words to your disk. Read this
before turning it on.**

Normally a recording is transcribed, typed, and thrown away — only the last 20
are kept, briefly, so the tray's *Re-transcribe last recording* has something to
work with. Archiving keeps them all instead: every recording you make, at your
microphone's full quality, next to a file containing exactly what you said.

Nothing is uploaded. Nothing leaves your machine. There is no account, no
telemetry and no network call in this feature — it writes two files to a folder
you choose and that is all it does. But it does mean a growing folder of your
own voice and a searchable record of everything you have dictated, so turn it on
deliberately, and think about who else can read that disk.

**Turning it on.** Add to `~/.local/share/voice-to-text/settings.conf`. Note the
directory: settings live in the *data* directory, not `~/.config/`. A stale
`~/.config/voice-to-text/settings.conf` from a pre-2.0 version may still exist on
your machine, and editing it does nothing at all.

```ini
archive=1
# Optional. Default: ~/.local/share/voice-to-text/archive
archive_dir="~/voice-archive"
# Optional. Oldest recordings are deleted past this. 0 = keep everything.
archive_max_files=5000
```

Restart the app. With `archive` absent or `0`, nothing is written and the app
behaves exactly as it did before this feature existed.

**What you get**, one folder per day:

```text
~/voice-archive/2026-09-03/vtt_20260903T034812_123.wav    your voice, 48 kHz 24-bit mono
~/voice-archive/2026-09-03/vtt_20260903T034812_123.json   what you said, plus when
```

The `.json` holds the transcript, the timestamp, the duration, the sample rate,
the model and the language. Note for anything reading these programmatically:
the `id` field is bare (`20260903T085053_813`) while the filenames carry a
`vtt_` prefix, so pair the two by stripping the prefix rather than assuming the
id is the filename stem. At the 5,000-file default the folder settles at
roughly 11 hours of audio, under a gigabyte.

The cap only ever deletes recordings this app wrote — files named `vtt_<id>.wav`
inside its own dated folders. Anything else in `archive_dir` is left alone.

**Turning it off.** Set `archive=0` (or delete the line) and restart. Recordings
already archived stay where they are — turning the feature off does not delete
anything.

**Deleting everything.** The archive is an ordinary folder. Delete it the way
you would any other, or from a terminal:

```bash
rm -rf ~/.local/share/voice-to-text/archive      # or your own archive_dir
```

---

## Build from source

One Rust crate, built with `cargo` on every platform. You need Rust (rustup),
cmake, and libclang (for whisper-rs bindgen).

```bash
git clone --recurse-submodules https://github.com/powell-clark/voice-to-text.git
cd voice-to-text
cargo build --release      # output: target/release/vtt[.exe]
```

The speech engine, whisper.cpp, is pinned as a submodule
(`third_party/whisper.cpp`) and built by a patched `whisper-rs-sys`
(`third_party/whisper-rs-sys`). In a checkout made without
`--recurse-submodules`, run `git submodule update --init` first.
`vtt --version` prints the whisper.cpp release the binary was built from.

- **Windows** — needs the Vulkan SDK + VS Build Tools (C++); the helper
  `scripts/build-windows.ps1` auto-discovers cmake/libclang and builds.
- **Linux (Ubuntu 24.04)** — `sudo apt install build-essential pkg-config cmake
  glslc libclang-dev libgtk-3-dev libayatana-appindicator3-dev libasound2-dev
  libvulkan-dev libxtst-dev libnotify-bin`. Ubuntu 22.04 has no `glslc`
  package, so this line does not work there; use the PPA. To build a local
  `.deb`, also `sudo apt install devscripts debhelper`, then run
  `bash scripts/release-local.sh --install`.
- **macOS** — `brew install cmake`, then `cargo build --release`.

See [`docs/GENERATED-PLATFORM-SPEC.md`](docs/GENERATED-PLATFORM-SPEC.md) for
the per-platform capability spec (generated from feature cards — re-run
`scripts/generate-platform-spec.sh` after editing one) and
[`AGENTS.md`](AGENTS.md) for build/packaging commands.

---

## Troubleshooting

- **Confirm the version:** `vtt --version` on every platform.
- **No transcription / GPU not used:** enable logging from the tray, then check
  today's log (`%LOCALAPPDATA%\voice-to-text\` on Windows,
  `~/.local/share/voice-to-text/` on Linux). The log shows the GPU device and
  per-transcription timing.
- **Linux hotkey not working:** requires X11 (`echo $XDG_SESSION_TYPE` →
  `x11`); Wayland is on the roadmap. No tray icon? Install
  `libayatana-appindicator3-1` (GNOME also needs the AppIndicator extension).
- **macOS:** grant Microphone, Accessibility, and Input Monitoring permissions
  (System Settings → Privacy & Security) on first run.

Still stuck? [Open an issue](https://github.com/powell-clark/voice-to-text/issues).

---

## Architecture

Since v2.0, the whole app is a single Rust crate doing in-process `whisper-rs`
inference (the older C/Python/ObjC hybrid was removed). Audio via `cpal`,
transcription via `whisper-rs` (Vulkan/Metal), tray via `gtk`/AppIndicator on
Linux and `tray-icon`/`muda` on Windows+macOS, text injection via `enigo`,
hotkey via X11 `XGrabKey` (Linux) / `rdev` (Windows/macOS).

## Contributing

PRs welcome — [conventional commits](https://www.conventionalcommits.org/).
Install the pre-push hook (`bash scripts/git-hooks/install.sh`) to run the same
fmt/clippy/test/build checks as CI before pushing.

## Credits

[whisper.cpp](https://github.com/ggerganov/whisper.cpp) ·
[whisper-rs](https://github.com/tazz4843/whisper-rs) ·
[cpal](https://github.com/RustAudio/cpal) ·
[enigo](https://github.com/enigo-rs/enigo) ·
[OpenAI Whisper](https://github.com/openai/whisper) ·
[NVIDIA Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)
(CC-BY-4.0) ·
[SPIRV-Headers](https://github.com/KhronosGroup/SPIRV-Headers)

## License

Apache License 2.0 — see [LICENSE](LICENSE). Copyright © 2025–2026 Powell-Clark Limited.
