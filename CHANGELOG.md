# Changelog

All user-facing changes are documented here. Installed versions on
Debian/Ubuntu can also be inspected via `apt changelog voice-to-text`
or `vtt --version`.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versioning: [SemVer](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- **Talk to a terminal or chat without touching the keyboard.** Turn on
  **Press Enter after typing** (Settings → Output, or `submit=1` in
  settings.conf) and each dictation is sent as soon as it is typed: hold
  Scroll Lock, speak to Claude Code in the VS Code terminal, let go, and it
  goes. Off by default.
- **Starting to speak silences the read-aloud app.** When the
  read-aloud tray app (the one that reads selected text with F9) is installed, pressing the record key stops anything it is reading, so the
  microphone never records a spoken reply. With its `claude-speak` hooks,
  that makes a spoken conversation with Claude Code.
- **Hands-free mode: no key needed.** Turn on **Hands-free** (Settings →
  Output, or `hands_free=1`) and voice-to-text listens all the time: start
  speaking and it records, pause for 0.9 s and it types what you said
  (`turn_pause_ms`, 300–5000, sets the pause). The hotkey keeps working
  beside it. Talking over the read-aloud app stops it, but only for speech
  clearly louder than the speakers, so Claude's own voice is not taken for
  yours; headphones or an echo-cancelling microphone make this reliable.
  Off by default.
- **`vtt --turns <file>`** prints where hands-free would start and end each
  turn in a recording, to check the pause length on your own speech.

### Changed
- **No greyed Status row in the tray menu.** The icon shows ready, recording
  and transcribing. On Linux, anything it cannot show, such as a model
  downloading or a microphone that gave no sound, is written beside the icon.
  On Windows and macOS, hover over the icon to read the status.

### Fixed
- **Voice to Text in the app grid now restarts the service after a tray
  Quit on GNOME.** 2.6.0 announced this, but on a desktop that systemd
  itself starts, as Ubuntu's is, the launcher mistook itself for the service
  and ran a separate copy with no automatic restart. `vtt --foreground`
  still runs the app in the terminal.

## [2.6.0] — 2026-12-15

### Added
- **Spoken prices type as figures.** Say "Total cost ten pounds. Am I
  giving two hundred and forty pounds?" and it types "Total cost £10. Am I
  giving £240?". "One pound fifty" types as "£1.50" and "250 pounds" as
  "£250". A weight such as "two pounds of flour", and "pound" as a verb, are
  left as spoken. Set `money_figures=0` in settings.conf to turn it off.
- **Accents come back on a short list of loanwords.** "Touche" types as
  "Touché", and café, née, fiancé, fiancée, cliché and déjà vu likewise,
  keeping your capitals. "Resume" is left alone, since it is also an English
  word. Set `accents=0` in settings.conf to turn it off.

Both run before your correction list, so a correction you have written
still has the final say. `--file` applies them too.

### Changed
- **A shorter tray menu.** The Microphone row, which only showed the device
  name, and the Hotkey row are gone; change the hotkey under Settings. The
  Logging on/off switch now sits at the top of the Logs submenu, on Linux,
  Windows and macOS alike.
- **`--file` refuses an unfinished WAV file.** A WAV whose header lengths
  were never written, as a recorder leaves when it stops mid-write, now gets
  an error instead of being read as no audio. A WAV whose data is shorter
  than its header declares is still refused. WAV files are now read by the
  same library that reads mp3, m4a and flac, and the WAV files the app
  writes are unchanged, byte for byte.

### Removed
- **The optional CT2 backend** and the Backend row in the tray menu. If your
  settings.conf says `backend=ct2`, the line is ignored and dictation runs
  on the built-in engine; the next time settings are saved the line goes.

### Fixed
- **`vtt --doctor` passes for an upgraded install that still has an old
  settings file.** A `settings.conf` left under the config directory
  (`~/.config` on Linux) by a version before 2.0 is not read, and it made the
  check fail. It is now a note that names the file, and the check passes if
  nothing else is wrong. On macOS the check no longer calls the live
  settings file stale.
- **Voice to Text in the app grid brings dictation back after a tray
  Quit** (Linux). Quit stops the vtt service, and the launcher used to
  start a separate copy outside it, with no automatic restart. It now
  starts the service again and exits. Run `vtt --foreground` to run in
  the terminal instead; `--file`, `--doctor`, `--help` and `--version`
  are unchanged.
- **The Linux settings window fits on screen.** It ran off the bottom of
  the screen, leaving Save and Cancel under the dock. Settings are now
  grouped into four tabs (General, Transcription, Output, Audio and
  privacy), the window opens no taller than the screen less its panels and
  dock, and Save and Cancel stay visible however short you make it.

### Security
- **Security updates to the libraries the app is built on**, clearing nine
  advisories published since 2.5.2: serde_json 1.0.157 (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, RUSTSEC-2026-0659), url 2.5.9 (RUSTSEC-2026-0592),
  quinn-udp 0.5.16 (RUSTSEC-2026-0538), rustls-webpki 0.103.17
  (RUSTSEC-2026-0382), webpki-roots 1.0.12 (RUSTSEC-2026-0381), rustix 1.1.6
  (RUSTSEC-2026-0486) and tokio 1.54.1 (RUSTSEC-2026-0386). clipboard-win
  moves to 5.4.3 and pin-project-lite to 0.2.19 because the versions in use
  were withdrawn.
- **An unmaintained date library is gone** (chrono, RUSTSEC-2026-0543, no
  fixed release). Dates and times look as they did, now formatted by the app
  from the system clock and time zone. An archive sidecar's `recorded_at`
  now always carries milliseconds, where it carried up to nanoseconds.

---

## [2.5.2] — 2026-10-15

### Fixed
- **Long Parakeet dictations arrive whole.** Parakeet now decodes a
  recording longer than 20 seconds in chunks cut at pauses between words,
  then joins the text in order. Fed whole, an 84-second dictation lost two
  sentences near its end; decoded in chunks, it kept them. Recordings of 20
  seconds or less are decoded exactly as before, and Whisper is unchanged.
- **The Windows installer builds again.** The installer named its icon by a
  path the build tools could not find, so the 2.5.1 build produced no
  Windows installer.
- **Intel Macs get a binary again.** The release built it on a GitHub runner
  that no longer exists; it now builds on the current Intel runner.

### Changed
- Local `.deb` builds (`scripts/release-local.sh`) leave nothing in the
  folder above the repository: the `.deb`, `.build`, `.buildinfo` and
  `.changes` go to `build-archives/`, as PPA releases' already do.
- The PPA source package drops a lintian override for a file it no longer
  contains.

## [2.5.1] — 2026-10-14

### Changed
- **Hold the key for as long as you talk.** The five-minute recording limit
  is gone, and so is the "Recording limit reached" notification. While the
  key stays held, a long dictation is cut into segments of about four
  minutes, each at a pause between words, and each is transcribed in the
  background while you keep talking. Nothing is typed while the key is down:
  when you let go, the whole dictation is typed in order into the window
  that has focus, just as a short one is. A long dictation finishes sooner
  after you let go, because only its last few minutes are still to
  transcribe. With archiving on, each segment is archived as its own
  recording, with its own sidecar.
- **`vtt --file` cuts long files at pauses.** A file over four minutes is
  cut the way a held key is, at the first pause after every four minutes,
  rather than every five minutes wherever that falls, so a word is no
  longer split between two pieces.
- **If a key release is ever lost, the safety stop comes after an hour,**
  rather than five minutes, and it types everything captured.

### Added
- **A release smoke test.** Run by hand from GitHub Actions (Smoke), it
  builds the app on Linux and transcribes a short public-domain speech clip
  with Whisper small.en and with Parakeet, failing if the engine crashes,
  prints nothing or misses the expected words.

### Security
- **rustls 0.23.46 for model downloads**, clearing RUSTSEC-2026-0346,
  RUSTSEC-2026-0347, RUSTSEC-2026-0348 and RUSTSEC-2026-0349, all
  published on 14 October 2026 against 0.23.45.

## [2.5.0] — 2026-10-13

### Added
- **A second speech engine: NVIDIA Parakeet.** Pick **parakeet-v3** from the
  tray's model menu (or `model=parakeet-v3` in `settings.conf`) and dictation
  runs on Parakeet TDT 0.6B v3 instead of Whisper; pick any Whisper model to
  switch back. Parakeet is a different kind of model, trained separately, and
  it does not feed each stretch of audio the text of the one before, which is
  how Whisper's repeating-sentence loop starts. It covers 25
  European languages and detects which one you are speaking, so it ignores the
  language setting and the initial prompt; your corrections still apply. The
  638 MB model downloads on first use, with progress, and is checked against
  its published checksum. Model by NVIDIA, licensed CC-BY-4.0 (credited in
  About). Whisper large-v3-turbo stays the recommended model: without a
  prompt Parakeet misses some names Whisper gets.
- **One Settings window (Linux).** The tray's "Customize Transcription
  Settings" dialog is now **Settings...**, and it also sets the hotkey, the
  language, the model and the input device. A new input device takes effect
  after a restart.
- **The tray says when a newer release is out.** Once at startup the app asks
  GitHub's public Releases API for the latest version; when it is newer, the
  tray shows "Update available: <version>", which opens the release page.
  Nothing is downloaded or installed, and an offline or failed check stays
  silent.
- **`vtt --file` reads MP3, M4A, AAC and FLAC as well as WAV, at any sample
  rate.** Files over five minutes are transcribed in pieces, with progress on
  stderr; stdout carries only the transcript.
- **A Logs submenu on Windows and macOS.** The tray lists the daily log files,
  newest first, and opens the one you pick, as the Linux tray already did.
- **An About window on Windows.** About in the tray opens a window with the
  version and the project link, instead of only writing a log line.
- **A Windows app icon and version information.** `vtt.exe` carries an icon
  and its version, and the installer uses the same icon for its Start Menu
  shortcut and its Add/Remove Programs entry.
- **An optional CTranslate2 (faster-whisper) backend.** Set `backend=ct2` in
  `settings.conf` to transcribe through a persistent Python daemon instead of
  the built-in engine. The tray shows which backend is in use, and the app
  falls back to the built-in engine if the daemon fails to start or stops.
  The Linux package ships the daemon script in
  `/usr/share/voice-to-text/ct2-daemon/` but adds no Python dependency:
  install its `requirements.txt` yourself to use it. The default stays the
  built-in engine, with no Python.

### Changed
- **The command is now `vtt` on every platform.** On Linux it was
  `vtt-linux`; the package keeps `/usr/bin/vtt-linux` as a link to `vtt`, so
  existing scripts and shortcuts keep working, and `vtt --doctor` recognises a
  running instance under either name.
- **The speech engine is whisper.cpp 1.9.5** (was 1.8.3), pinned in the
  repository so every build uses the same release. `vtt --version` and the
  start of each day's log now name it. On short dictation it writes the same
  words as before. `vtt --file` also prints, on stderr, how long the
  transcription itself took, so engines can be compared from the command line.
- **Recordings over 30 seconds skip their silences before Whisper reads
  them.** Long pauses are where Whisper's repeating-sentence loops start; on
  both recordings that had looped, this keeps every sentence once without
  needing the loop repair, and long dictation transcribes faster. Shorter
  recordings are untouched. The small voice-detection model (under 1 MB)
  downloads with the first Whisper model load.
- **Picking a model in the tray loads it straight away**, behind the
  "Loading" status, instead of on your next key press. Parakeet's first-ever
  start on a machine prepares the GPU for about 25 seconds; that now happens
  then, not in the middle of a dictation.

### Fixed
- **The app no longer needs the exact processor of the machine that built
  it.** The speech engine was compiled for the build machine's own CPU, so a
  release could stop with an "illegal instruction" crash on an older or
  different processor. It now targets a fixed baseline any x86-64 CPU with
  AVX2 meets (roughly 2013 onwards); measured speed is within 5% of before.
- **Release binaries no longer contain the build machine's file paths.**
  Panic locations and the speech engine's own diagnostics used to carry the
  absolute paths of the machine that built the release. Every shipped binary
  is now built with those paths remapped, and the release build refuses a
  binary that still holds one.
- **A long dictation no longer turns into one sentence repeated to the end.**
  Whisper reads long audio in 30-second windows and feeds each window the text
  of the one before, so one bad window could repeat itself for the rest of the
  recording and lose everything after it. When a transcript repeats a sentence
  (or a short run of sentences) three or more times in a row, the app now
  transcribes that recording again in pause-aligned pieces under 30 seconds,
  each one fresh, and removes any repeat that survives. On a 3-minute
  recording that had lost its second half, the full text came back. Ordinary
  dictation is untouched: the extra pass runs only when a loop is detected, and
  the log records one line with counts, never your words.
- **The Linux tray's Logs submenu stays current.** It used to keep the list it
  had when the app started; it now checks the log folder every three seconds
  and picks up a new day's log.

### Security
- **Changes are checked for personal data before they leave the machine.**
  The repository's pre-push hook refuses a push whose commits carry the
  committer's home path, hostname or private repository names, a value from a
  local replacement list, or a compiled ELF, PE or Mach-O file. It prints
  counts and file names only, never the matched value. The packaged binary is
  built at release time and is never committed.
- **The TLS library used for model downloads is updated** to rustls 0.23.45,
  clearing RUSTSEC-2026-0285.

---

## [2.4.0] — 2026-09-04

### Added
- **Your dictation can now be archived as high-quality audio with its
  transcript.** Off by default. Turned on, every recording is saved at your
  microphone's own sample rate at 24-bit, beside a JSON file holding exactly what
  you said, in one folder per day, capped so it cannot fill your disk. Nothing is
  uploaded. See *Archiving your recordings* in the README for what is stored,
  where, how to switch it off and how to delete it.

- **Steady low-frequency noise is filtered out before transcription.** Desk and
  fan rumble is cut by a high-pass on the audio sent to Whisper; measured on real
  dictation, four fifths of the background energy sits in the band it removes.
  Off by default — set `denoise=1` in `settings.conf` to enable it. Archived
  audio is never filtered.
- **`vtt-linux --doctor` tells you whether the app running is the app you
  installed.** Reports the version, which settings file is actually read, where
  archiving writes, and whether a running process is holding a replaced binary —
  naming the process and the command to fix it, and exiting non-zero so a script
  can gate on it.
- **The archive cap only deletes recordings this app wrote.** Pointing
  `archive_dir` at a folder that already held audio could previously have let
  the oldest-first cap remove unrelated files; it now matches only its own
  `vtt_<id>.wav` names inside its own dated folders.
- **Archiving and rumble filtering are switchable from the tray.** Both were
  settings-file-only; the archiving checkbox states plainly that it saves your
  voice and your words to disk, and shows where they go.
- **The correction dictionary is editable from the tray.** Open *Customize
  Transcription Settings* and there is now a box for your `misheard => correct`
  pairs, one per line, instead of hand-editing `settings.conf`. Emptying the box
  removes them all.

### Changed
- **Recording now captures at 48 kHz instead of 16 kHz.** Whisper still
  receives 16 kHz — the audio is resampled once, on the finished recording,
  immediately before transcription — so transcription accuracy is unchanged.
  Capturing at the microphone's real rate is what makes an archived recording
  worth keeping; 16 kHz threw away detail that upsampling cannot bring back.

### Fixed
- **`vtt-linux --file` now transcribes the way the hotkey does.** Batch mode
  ignored your initial prompt and skipped the correction dictionary, so the same
  recording could come out differently from a live press with nothing to say
  why. It now applies both, which also lets `scripts/accuracy-compare.sh`
  measure the app rather than a different code path.

---

## [2.3.11] — 2026-08-18

### Fixed
- **The microphone can no longer be left recording after you let go.** The key
  handler waited for the previous transcription to finish typing on the same
  thread that delivers key-release events, so a real release queued behind
  that wait, arrived a fraction of a millisecond after the recording started,
  and was discarded as an auto-repeat artefact. The recording flag stayed set
  and no further keypress could clear it, so the mic stayed open, the audio
  clipped, and Whisper returned the same hallucinated phrase over and over —
  each one typed out. The wait now runs off the event thread, a release always
  stops the recording, and a watchdog force-stops any hold that outlives the
  buffer cap.
- **A quick tap is no longer reported as a dead microphone.** A tap can end
  before the audio backend delivers its first buffer, and any zero-sample
  capture was diagnosed as a dead stream however briefly the key was held —
  leaving a red error icon in the tray, firing a notification, and re-opening
  the capture stream for nothing. The hold is now timed from the press, so a
  genuinely dead device is still detected while a hasty tap is just discarded.
- **The Customize Hotkey dialog refuses keys you type with.** Push-to-talk
  holds its key globally, so binding space or a letter removed that character
  from every application and started a recording on every press. Space and
  Return are also the keys that activate a focused button, which made them
  easy to capture by accident. Printable keys and the editing keys are now
  rejected with an explanation, and startup warns when an existing
  `settings.conf` already carries one.

## [2.3.10] — 2026-07-17

### Fixed
- **"Copy last transcription" survives the copy.** It now holds the
  X11/Wayland clipboard selection itself (via xclip/xsel, or wl-copy on
  Wayland), instead of silently becoming a no-op for anyone not running a
  clipboard manager such as CopyQ.
- Model downloads hard-fail on a SHA-256 mismatch instead of using the corrupt
  file.
- The macOS paste fallback sends Cmd+V rather than Ctrl+V.
- Coredump capture plus an FFI/unsafe audit hardening pass.

### Added
- **"Re-transcribe last recording"** in the tray re-runs transcription on the
  newest recording and re-types the result — a recovery net for when typed
  output is lost to the wrong window being focused.
- `--file`/`-f` batch-transcribes a 16 kHz WAV to stdout and exits, with clean
  pipes and exit codes (no tray, no hotkey).
- The selected input-device index is honoured when opening the capture stream,
  falling back to the default device.

### Security
- `rustls-webpki` bumped to 0.103.13 (RUSTSEC-2026-0104).

## [2.3.9] — 2026-07-10

### Fixed
- **Recordings no longer silently die when your microphone changes.** vtt held
  one audio capture stream open from startup forever; if the mic re-enumerated
  (USB re-plug), the audio session restarted (logout/login), or
  PipeWire/WirePlumber suspended the source, every recording came back with
  zero samples until vtt was manually restarted. The stream is now
  self-healing: a stream error flags it dead and the next recording re-opens
  it against the current default device, and any zero-sample capture
  immediately re-opens the stream so the following press works.
- **"Recording too short (0.00s)" no longer masks a dead microphone.** A
  capture that produces zero samples is now reported honestly as
  "No audio captured — check microphone" (tray status, error icon, and a
  desktop notification on Linux) instead of blaming your timing.
- **vtt now restarts automatically after a crash.** The systemd unit uses
  `Restart=always` (was `on-failure`, which missed clean-but-wrong exits),
  and tray Quit now stops the service properly via `systemctl --user stop vtt`
  so an intentional quit stays quit instead of fighting the restart policy.

### Added
- **Correction dictionary.** A user-editable list of `misheard -> correct`
  word/phrase pairs in `settings.conf`, applied deterministically after
  transcription — fixes recurring mistranscriptions (names, jargon) that the
  `initial_prompt` bias alone cannot pin down.

### Security
- `anyhow` bumped 1.0.102 → 1.0.103 (RUSTSEC-2026-0190).

## [2.3.8] — 2026-06-26

### Changed
- **Voice to Text now starts at login by default on Windows.** On first launch
  it registers itself under the per-user `HKCU\...\Run` key so it's ready after
  a reboot without hunting for the tray toggle. You stay in control: untick
  **"Start at login"** in the tray menu to turn it off, and that choice sticks
  (the default is applied exactly once, even across upgrades). Existing installs
  pick this up on their next launch. (TASK-VTT109)

## [2.3.7] — 2026-06-26

### Fixed
- **Releases publish smoothly, every time.** The release pipeline no longer
  hangs when GitHub is short on scarce macOS Intel (`macos-13`) runners. The
  Intel binary is now a best-effort job that attaches whenever it gets
  scheduled; un-drafting the release waits only on the three always-available
  runners (Linux, Windows, Apple-Silicon macOS). v2.3.6 sat as a draft for an
  hour because its Intel job was stuck in GitHub's queue — that can't block a
  publish anymore.
- **A warning can never again fail a release.** The release build now runs with
  lint off (`RUSTFLAGS` unset); `-D warnings` + clippy stay enforced on every PR
  by CI. This is the class of bug that silently broke v2.3.4/2.3.5.
- Every release job now has a timeout, so a hung or queued runner fails fast
  instead of stalling the whole release indefinitely.

### Note
- **Windows tray icon:** the icon is registered correctly — Windows 11 hides new
  notification-area icons in the overflow (`^`) flyout by default. Drag it onto
  the taskbar once to pin it. A branded app/installer icon is tracked separately
  (TASK-VTT108).

## [2.3.6] — 2026-06-26

### Fixed
- **Releases were silently broken since v2.3.4** — the new `autostart` module is
  only used by the Windows/macOS tray, so on Linux it was dead code, and the
  Linux release job builds with `-D warnings`. That failed the job that *creates*
  the GitHub release, so v2.3.4 and v2.3.5 never published. `autostart` is now
  cfg-gated to Windows/macOS. **This is the first release to actually ship the
  v2.3.4/2.3.5 work** (autostart, live status, macOS Intel binary, README).
- **CI green again**: removed a no-op `mem::forget` on a `Copy` handle (Windows
  singleton), and upgraded `quinn-proto` to 0.11.15 to close RUSTSEC-2026-0185.

## [2.3.5] — 2026-06-26

### Added
- **macOS Intel builds** — releases now attach **both** `vtt-macos-intel`
  (x86_64) and `vtt-macos-arm64` (Apple Silicon), each built natively. Previously
  only an Apple-Silicon binary shipped, which would not run on Intel Macs.

### Changed
- **README rewritten** — trimmed from 400+ lines, corrected (the old macOS
  Homebrew-cask install and `make`-based build steps no longer existed), and
  given a proper Windows install section. Deep per-platform detail now lives in
  `docs/PLATFORM-PARITY.md`.
- **Release-manager agent** updated to the report-by-default model (ship only on
  an explicit confirmation phrase) and the real CI multi-platform pipeline.

## [2.3.4] — 2026-06-26

### Added
- **Start at login (Windows)** — a "Start at login" toggle in the tray menu
  registers/removes a per-user `HKCU\…\Run` entry (no admin), so VTT launches
  with your session — parity with the Linux systemd user service (TASK-VTT094).
  Linux/macOS backends are stubbed pending their own mechanisms.

### Fixed
- **Tray status stuck on "Initializing…"** — the menu's status line was created
  then dropped, so it never updated. It now reflects the live state
  (Ready / Recording… / Transcribing… / model-download progress), and the tooltip
  matches.

## [2.3.3] — 2026-06-26

### Fixed (Windows ↔ Linux parity)
- **Tray icon now reflects state** — idle (green) → recording (red) → processing
  (amber) — and the tooltip shows the live status (e.g. model-download progress).
  The portable tray previously only logged these and never updated the icon.
- **Hotkey auto-repeat suppressed** — holding a non-toggle hotkey (F-key, letter)
  no longer re-fires the start event via OS key-repeat; only the first press and a
  real release count (parity with the Linux X11 auto-repeat filter).
- **Clipboard set as Ctrl+V fallback** after typing on Windows, matching the Linux
  behaviour where the transcription is also placed on the clipboard.

### Added
- `docs/PLATFORM-PARITY.md` — Linux↔Windows parity spec aggregated from the
  maintained feature cards, with a gap register tracking every remaining Windows
  difference.

## [2.3.2] — 2026-06-26

### Fixed
- **Windows tray icon had no menu**. The event loop never pumped the Win32
  message queue, so the tray icon's hidden window ignored clicks. It now pumps
  messages each tick — right-click opens the menu (quit, model, language).
- **Windows typed text was garbled** — leading/upper-case characters dropped and
  reordered (`[oice] esting … .VT`). Windows now types the whole transcript in one
  `enigo.text()` batch instead of the char-by-char path, and no longer probes for
  Linux-only `xdotool` on every transcription.
- **Tray model menu listed dead names**. The portable tray showed pre-2.0
  `W base` / `CT2 …` labels that didn't match any model; it now lists the real
  catalogue (`small`, `medium`, `large-v3-turbo`, …) so selecting one works.

## [2.3.1] — 2026-06-26

### Fixed
- **Windows: a console window opened alongside the tray app**. The binary was
  built as a console program, so launching it popped a terminal. It now builds
  as a windowed app (`windows_subsystem = "windows"`) — the system-tray icon is
  the only UI. Logs still go to `%APPDATA%\voice-to-text\logs\`. `--version` /
  `--help` still print when run from a terminal (the process re-attaches to the
  parent console).

## [2.3.0] — 2026-06-26

### Added
- **GPU acceleration on Windows (Vulkan)**: Whisper inference now runs on the
  GPU via Vulkan — vendor-neutral, so one build accelerates NVIDIA, AMD, and
  Intel without a CUDA Toolkit dependency. Verified on an NVIDIA GPU
  (`using Vulkan0 backend`, NV_coopmat2 tensor cores). Falls back to CPU
  automatically when no Vulkan device is present. Completes the Windows half of
  GPU acceleration; Linux already shipped Vulkan, macOS uses Metal.

### Fixed
- **Windows GPU build exceeded MAX_PATH**: whisper.cpp's nested
  `vulkan-shaders-gen` sub-build tripped MSBuild FileTracker's 260-char path
  limit (`FTK1011`). The Windows build now uses a short `CARGO_TARGET_DIR` so
  generated paths stay under the limit (`scripts/build-windows.ps1` sets this
  automatically; CI does too).

## [2.2.0] — 2026-06-25

### Added
- **Windows 11 support — verified on x86-64 hardware**: voice-to-text now
  builds, launches, and transcribes on Windows. Push-to-talk (Scroll Lock),
  in-process Whisper transcription (CPU), the system-tray menu, and text
  injection all run natively. Ships as a `.msi` installer.
- **End-to-end transcription test**: a synthesized-speech WAV fixture is decoded
  and run through the real Whisper engine, asserting the transcript — proves the
  audio→text path with no microphone (opt-in: `cargo test -- --ignored`).
- **`scripts/build-windows.ps1`**: reproducible Windows build that auto-discovers
  cmake and libclang from a standard VS Build Tools install, so a fresh machine
  builds without hunting for native toolchain bits.

### Fixed
- **Audio capture crashed at launch on Windows**: WASAPI shared mode rejects the
  hardcoded 16 kHz mono stream request that ALSA silently resampled on Linux. The
  capture path now falls back to the device's native format (e.g. 48 kHz),
  down-mixes to mono, and resamples to 16 kHz in software — so the app starts on
  Windows microphones instead of exiting with a stream-configuration error.
- **Debug recordings lost on Windows**: `write_wav` wrote to a hardcoded `/tmp`,
  which resolves to a non-existent `C:\tmp` on Windows. Now uses the platform
  temp directory (still `/tmp` on Linux).

## [2.1.0] — 2026-05-05

### Fixed
- **Sentence-starter characters dropped (I, T, Y, C)**: switched typing
  from `enigo` `Key::Unicode` to `xdotool type --clearmodifiers`,
  which sidesteps the XKB keysym remap race that was eating the first
  character of many sentences. Keystroke delay tuned to 12 ms.
  `xdotool` is now a package dependency; falls back to `enigo` if
  the binary is missing.
- **`apt upgrade` left old binary running**: postinst now `try-restart`s
  vtt-linux so the new version actually takes effect immediately.
- **Hotkey settings silently truncated**: keycode capture and press
  handler both reject values > 255 with a clear error instead of
  wrapping into garbage.
- **Stale postrm message** referenced v1.x cache paths — corrected for
  v2.0+ layout.
- **About dialog** now reads "Hold and release" — matches push-to-talk.

### Added
- **`--version` / `-V` and `--help` / `-h` flags**: print and exit
  before GTK / singleton init, so users can confirm the installed
  version from a terminal without launching the tray.
- **Singleton lock surfaces the holding PID** with a ready-to-paste
  `kill` command instead of a bare "already running".
- **Worker-thread death is surfaced via `notify-send`** instead of
  silently dropped.
- **Helpful error when no default input device is configured**, with
  a pointer at `pavucontrol`.
- **Version logged on startup** for easier issue triage.

### Changed
- **Tray model menu** is now derived from the `MODELS` catalogue —
  adding a model in `src/models.rs` automatically wires it into the
  UI.
- **`resolve_variant`'s `.en` check** is derived from `MODELS` rather
  than hardcoded.
- **`singleton_lock` runs before `logging::init`** so failed start
  attempts no longer pollute the daily log.
- **`vtt.service`**: dropped stale `PYTHONPATH`, now passes
  `XDG_SESSION_TYPE` for Wayland/X11 detection.

### Internal
- GitHub Actions CI with `cargo audit`, pre-push hook for offline
  developer checks.
- 63+ unit tests across audio, settings, models, tray, logging,
  hotkey, and transcribe modules.
- ADR-0004 documents the lightweight regression testing approach.
- SECURITY.md added for responsible disclosure.
- Dead code cleanup, lintian fixes, unused `gdk` dependency removed.
- `Cargo.lock` v3 guard added to `scripts/release-ppa.sh`.

---

## [2.0.5] — 2026-04-20

### Fixed
- **Typing stopped at £/é/—**: non-ASCII characters now type directly
  via `Key::Unicode`, not clipboard paste. The previous Ctrl+V paste
  was silently dropped in Claude Code TUI, Slack, and any app that
  doesn't bind Ctrl+V to paste.
- **Tray "Logs" submenu was stale on first open**: rebuilds now fire
  on the parent menu's `show` signal so the first hover shows today's
  log file.
- **Silent failure when log dir unreadable**: tray now renders an
  explicit `(log dir unreadable: …)` item instead of an empty menu.

### Added
- `--version` / `-V` and `--help` / `-h` CLI flags.
- 45 unit tests on pure helpers (settings, models, prefix composition,
  filler detection, log labels, audio truncation, legacy model-name
  migration, portable hotkey mapping).
- GitHub Actions CI — fmt, clippy (with `-D warnings`), test, build
  on every push and PR.
- Local pre-push git hook matching CI.
- `CHANGELOG.md` (this file).
- `ADR-0004` documenting the testing strategy.

### Changed
- Release script pins the pbuilder mirror to `mirror.bytemark.co.uk`,
  uses apt-based satisfydepends, and unsets `TMPDIR` before calling
  pbuilder. Four environmental chroot bugs fixed permanently.
- 60+ lines of dead code removed (`Settings::config_dir`,
  `logging::is_enabled/get_path`, `transcribe::load_wav`,
  `WorkItem::SwitchModel`, `TrayState.indicator/status_item`,
  `Audio.max_samples`, `RecordingResult::TooShort(f32)/TooQuiet(i16)`
  simplified to unit variants).
- README troubleshooting section updated for v2.0 (Vulkan not CUDA,
  per-day log filenames, no CT2 backend).
- All 27 clippy warnings fixed to zero.

---

## [2.0.4] — 2026-04-19

### Fixed
- `postinst` reads the installed version via `dpkg-query` instead of
  hardcoding it — no more stale banner after upgrades.

### Added
- First release to flow through the mandatory pbuilder chroot gate.
  Both noble and jammy chroots verified locally before any dput.

---

## [2.0.3] — 2026-04-19

### Fixed
- `debian/control` uses `libasound2t64 | libasound2` alternation so
  the package builds and installs on both jammy (22.04) and noble
  (24.04).

---

## [2.0.2] — 2026-04-19

### Changed
- `debian/rules` ships a pre-built `vtt-linux.prebuilt` binary instead
  of running `cargo build` in the Launchpad builder. Ubuntu Noble
  ships cargo 1.75 which cannot parse edition-2024 Cargo.toml
  manifests that modern crates use.

---

## [2.0.1] — 2026-04-19

### Fixed
- `Cargo.lock` pinned to format v3 for Launchpad Noble compatibility.

---

## [2.0.0] — 2026-04-16

### Changed
- **Rust rewrite**: replaced ~4,200 lines of C + 500 lines of Python
  with ~2,700 lines of Rust. The Whisper model now loads once
  in-process and remains resident for sub-second transcription
  regardless of clip length or model size — up from 3-8s per press
  on v1.x.

### Added
- Vulkan GPU acceleration (NVIDIA + AMD + Intel) — no CUDA Toolkit
  required.
- whisper-rs in-process inference (replaces Python + faster-whisper
  subprocess).
- GGML model download on demand from ggerganov/whisper.cpp HuggingFace.
- Default `ggml-small.en.bin` downloaded on first install via postinst.

### Removed
- Python runtime dependency (no `python3`, `pip install`,
  `faster-whisper`, `ctranslate2`).
- CT2 model caches at `~/.cache/huggingface/` no longer used — GGML
  models re-download on first selection.
- The `tiny`, `base`, and `distil-v3` models (replaced by
  `large-v3-turbo`, comparable speed, higher quality).

---

## Earlier

For releases before 2.0.0, see `debian/changelog`.
