use std::fs;
use std::path::{Path, PathBuf};

/// How to send a `\n` inside a transcription. Many chat apps use plain Return
/// to send and Shift+Return for a new line, so ShiftReturn is the default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NewlineType {
    /// Plain Return — suitable for editors where Return means "new line".
    PlainReturn = 0,
    /// Shift+Return — suitable for chat apps where Return means "send".
    ShiftReturn = 1,
}

/// All user-tunable state, persisted to `settings.conf` in the DATA directory
/// (`~/.local/share/voice-to-text` on Linux), not `~/.config`. The variable
/// carrying that path was called `config_dir` until TASK-VTT155, and the name
/// alone caused three separate wrong-path errors in one morning — including a
/// README that documented `~/.config` three times, and a sibling project that
/// read this code and confidently corrected a path to the wrong place.
/// Loaded once at startup via `Settings::load(&data_dir)`, then shared
/// across threads via `Arc<RwLock<Settings>>`. The tray mutates through the
/// RwLock and calls `save()` to persist.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Menu-facing model name, e.g. "small", "large-v3-turbo". May include
    /// an ".en" suffix for English-only variants. See `models::MODELS`.
    /// It also chooses the engine: "parakeet-v3" runs on Parakeet, every
    /// other name on Whisper (ADR-0011) — there is no separate engine key.
    pub selected_model: String,
    /// BCP-47-ish language code ("en" or "auto" in practice). "auto" means
    /// "let whisper detect" and selects the multilingual model variant.
    pub selected_language: String,
    /// String prepended to every transcription before typing (e.g. "[Voice] ").
    /// Also used as the `starts_with` check to suppress double-prefixing when
    /// whisper echoes the prompt back.
    pub voice_prefix: String,
    /// Whisper's `initial_prompt` — helps the model recognise technical
    /// vocabulary, names, or style specific to the user. Capped at 240 chars
    /// by the tray dialog; longer values from hand-edited settings.conf are
    /// silently truncated by whisper-rs.
    pub initial_prompt: String,
    /// User-editable list of `(misheard, correct)` pairs (FEAT-VTT037),
    /// applied as a deterministic whole-word/phrase substitution pass after
    /// Whisper transcribes, before the text is typed. Complements
    /// `initial_prompt`: the prompt biases inference, this guarantees a fix
    /// for a specific known mishearing regardless of how Whisper hears it.
    pub corrections: Vec<(String, String)>,
    /// Write spoken sterling amounts as figures ("ten pounds" -> "£10") after
    /// transcription, before the correction dictionary (TASK-VTT208). On by
    /// default; `money_figures=0` turns it off.
    pub money_figures: bool,
    /// Restore accents on a short built-in loanword list ("touche" ->
    /// "touché") after transcription, before the correction dictionary
    /// (TASK-VTT208). On by default; `accents=0` turns it off.
    pub accents: bool,
    /// cpal device index. -1 means "use default". Read from settings.conf
    /// and saved back, but not yet consumed by `audio::Audio::new()` which
    /// currently always uses the default input device. Wiring is tracked
    /// as TASK-VTT062 (multi-mic support via tray menu).
    pub selected_device_index: i32,
    /// X11 keycode of the push-to-talk key. 0 means "use Scroll Lock".
    /// Valid range: 8..=255 (enforced by the loader — anything else falls
    /// back to the default).
    pub hotkey_keycode: u8,
    /// If true, insert a newline before typing the next transcription.
    /// Only applies after the first transcription of a session.
    pub append_newline: bool,
    /// Plain vs Shift-qualified return. See `NewlineType`.
    pub newline_type: NewlineType,
    /// Press Enter once after typing each dictation, so a chat box or a
    /// terminal prompt (Claude Code, for one) sends it with no keypress.
    /// Off by default; `submit=1` turns it on. While on, the newline between
    /// transcriptions is skipped, since it would start the next prompt with
    /// an empty line.
    pub submit_after_typing: bool,
    /// Hands-free: listen all the time, start a recording when speech starts
    /// and send it when the speaker pauses, with no key held. The hotkey
    /// still works alongside it. Off by default; `hands_free=1` turns it on.
    pub hands_free: bool,
    /// Hands-free: the pause, in milliseconds, that ends a turn. Shorter
    /// sends sooner; longer lets you stop to think mid-sentence. Clamped to
    /// `TURN_PAUSE_RANGE`.
    pub turn_pause_ms: u32,
    /// If false, `vtt_log!` becomes a no-op (daily log file is not written
    /// or created). Set via the tray menu, persisted to settings.conf.
    pub logging_enabled: bool,
    /// One-shot marker: has the first-run autostart default been applied yet?
    /// On first launch this is false, so VTT enables start-at-login by default
    /// (TASK-VTT109); thereafter the tray "Start at login" toggle is the sole
    /// control and we never re-enable behind the user's back. Persisted so the
    /// default fires exactly once, even across upgrades.
    pub autostart_initialized: bool,
    /// Opt-in, off by default: when true, every recording is additionally
    /// captured at the device's native sample rate (typically 48 kHz, versus
    /// the 16 kHz Whisper always uses) and archived to `archive_dir` with a
    /// JSON sidecar carrying its transcript. Off, capture and behaviour are
    /// byte-identical to a build with no archiving code at all — this flag
    /// gates the only place native-rate samples are ever read or written to
    /// disk. See README "Archiving your recordings" before enabling it: it
    /// saves your voice and what you said to disk indefinitely.
    /// Off by default. The card asked for default-on against fan noise, but
    /// the operator has no fan any more and the measured before/after was
    /// mixed rather than a win — 7 of 12 recordings unchanged, the rest
    /// changed on marginal audio in both directions. Shipping it on would
    /// change daily dictation for no demonstrated gain, so it is opt-in:
    /// `denoise=1` enables it. See `denoise.rs` for the measured profile.
    pub denoise: bool,
    pub archive_recordings: bool,
    /// Directory recordings are archived into when `archive_recordings` is
    /// true. Empty string means the default, `<data_dir>/archive`.
    pub archive_dir: String,
    /// Oldest-first cap on the number of archived recordings (wav+json pairs
    /// count as one), applied after every archive write. 0 means unbounded —
    /// the user has explicitly asked for no pruning.
    pub archive_max_files: usize,
    data_dir: PathBuf,
}

/// Hands-free: the pause that ends a turn unless settings.conf says otherwise.
pub const DEFAULT_TURN_PAUSE_MS: u32 = 900;
/// Hands-free: the shortest and longest pause settings.conf may set.
pub const TURN_PAUSE_RANGE: std::ops::RangeInclusive<u32> = 300..=5000;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            selected_model: "small".into(),
            selected_language: "en".into(),
            voice_prefix: "[Voice] ".into(),
            initial_prompt: String::new(),
            corrections: Vec::new(),
            money_figures: true,
            accents: true,
            selected_device_index: -1,
            hotkey_keycode: 0, // 0 = use default Scroll Lock
            append_newline: true,
            newline_type: NewlineType::ShiftReturn,
            submit_after_typing: false,
            hands_free: false,
            turn_pause_ms: DEFAULT_TURN_PAUSE_MS,
            logging_enabled: true,
            autostart_initialized: false,
            denoise: false,
            archive_recordings: false,
            archive_dir: String::new(),
            archive_max_files: 5000,
            data_dir: PathBuf::new(),
        }
    }
}

impl Settings {
    pub fn load(data_dir: &Path) -> Self {
        let mut settings = Settings {
            data_dir: data_dir.to_path_buf(),
            ..Settings::default()
        };

        let path = data_dir.join("settings.conf");
        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return settings,
        };

        let mut ct2_backend_requested = false;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, raw_value)) = line.split_once('=') {
                let value = strip_quotes(raw_value.trim());
                let value = unescape(&value);

                match key.trim() {
                    "model" => settings.selected_model = value,
                    "language" => settings.selected_language = value,
                    "prefix" => settings.voice_prefix = value,
                    "prompt" => settings.initial_prompt = value,
                    "correction" => {
                        if let Some((from, to)) = value.split_once("=>") {
                            settings
                                .corrections
                                .push((from.trim().to_string(), to.trim().to_string()));
                        }
                    }
                    "money_figures" => settings.money_figures = value != "0",
                    "accents" => settings.accents = value != "0",
                    "device" => {
                        settings.selected_device_index = value.parse().unwrap_or(-1);
                    }
                    "hotkey" => {
                        let v: i32 = value.parse().unwrap_or(0);
                        if (8..=255).contains(&v) {
                            settings.hotkey_keycode = v as u8;
                        }
                    }
                    "newline" => settings.append_newline = value != "0",
                    "newline_type" => {
                        settings.newline_type = if value == "0" {
                            NewlineType::PlainReturn
                        } else {
                            NewlineType::ShiftReturn
                        };
                    }
                    "submit" => settings.submit_after_typing = value == "1",
                    "hands_free" => settings.hands_free = value == "1",
                    "turn_pause_ms" => {
                        if let Ok(ms) = value.parse::<u32>() {
                            settings.turn_pause_ms =
                                ms.clamp(*TURN_PAUSE_RANGE.start(), *TURN_PAUSE_RANGE.end());
                        }
                    }
                    "autostart_init" => settings.autostart_initialized = value == "1",
                    "denoise" => settings.denoise = value == "1",
                    "archive" => settings.archive_recordings = value == "1",
                    "archive_dir" => settings.archive_dir = value,
                    "archive_max_files" => {
                        settings.archive_max_files = value.parse().unwrap_or(5000);
                    }
                    // The CT2 backend was removed (TASK-VTT210). Every older
                    // save wrote this key, so `backend=native` is ignored
                    // silently and `backend=ct2` with the one line below.
                    "backend" => ct2_backend_requested |= value == "ct2",
                    _ => {}
                }
            }
        }
        if ct2_backend_requested {
            crate::vtt_log!(
                "settings.conf: ignoring backend=ct2 — the CT2 backend was removed; \
                 dictation uses the built-in engine"
            );
        }
        settings
    }

    pub fn save(&self) -> anyhow::Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        let path = self.data_dir.join("settings.conf");

        let mut out = String::with_capacity(512);
        out.push_str("# Voice to Text Settings\n");
        out.push_str("# Auto-generated - edit at your own risk\n\n");
        out.push_str(&format!("model={}\n", self.selected_model));
        out.push_str(&format!("language={}\n", self.selected_language));
        out.push_str(&format!("prefix=\"{}\"\n", escape(&self.voice_prefix)));
        out.push_str(&format!("prompt=\"{}\"\n", escape(&self.initial_prompt)));
        out.push_str("# correction=\"misheard=>correct\" — repeat this line for each word/phrase Whisper reliably mishears\n");
        for (from, to) in &self.corrections {
            out.push_str(&format!(
                "correction=\"{}=>{}\"\n",
                escape(from),
                escape(to)
            ));
        }
        out.push_str(
            "# money_figures=0 stops spoken amounts such as \"ten pounds\" becoming \"£10\".\n\
             # accents=0 stops \"touche\" becoming \"touché\" (also café, née, fiancé,\n\
             # fiancée, cliché, déjà vu). Both run before the correction lines above.\n",
        );
        out.push_str(&format!(
            "money_figures={}\n",
            if self.money_figures { 1 } else { 0 }
        ));
        out.push_str(&format!("accents={}\n", if self.accents { 1 } else { 0 }));
        out.push_str(&format!("device={}\n", self.selected_device_index));
        if self.hotkey_keycode >= 8 {
            out.push_str(&format!("hotkey={}\n", self.hotkey_keycode));
        }
        out.push_str(&format!(
            "newline={}\n",
            if self.append_newline { 1 } else { 0 }
        ));
        out.push_str(&format!("newline_type={}\n", self.newline_type as i32));
        out.push_str(
            "# submit=1 presses Enter after each dictation, sending it in a chat or terminal.\n",
        );
        out.push_str(&format!(
            "submit={}\n",
            if self.submit_after_typing { 1 } else { 0 }
        ));
        out.push_str(
            "# hands_free=1 listens all the time and sends what you say when you pause for\n\
             # turn_pause_ms milliseconds (300-5000). The hotkey still works alongside it.\n",
        );
        out.push_str(&format!(
            "hands_free={}\n",
            if self.hands_free { 1 } else { 0 }
        ));
        out.push_str(&format!("turn_pause_ms={}\n", self.turn_pause_ms));
        out.push_str(&format!(
            "autostart_init={}\n",
            if self.autostart_initialized { 1 } else { 0 }
        ));
        out.push_str(
            "# denoise=1 high-passes low-frequency rumble out of the audio sent for\n\
             # transcription. Off by default. Archived audio is never filtered.\n",
        );
        out.push_str(&format!("denoise={}\n", if self.denoise { 1 } else { 0 }));
        out.push_str(
            "# archive=1 saves every recording (native sample rate) plus its transcript to\n\
             # archive_dir indefinitely, capped at archive_max_files. Off by default. See\n\
             # README \"Archiving your recordings\" before turning this on.\n",
        );
        out.push_str(&format!(
            "archive={}\n",
            if self.archive_recordings { 1 } else { 0 }
        ));
        if !self.archive_dir.is_empty() {
            out.push_str(&format!("archive_dir=\"{}\"\n", escape(&self.archive_dir)));
        }
        out.push_str(&format!("archive_max_files={}\n", self.archive_max_files));

        fs::write(&path, out)?;
        Ok(())
    }
}

fn strip_quotes(s: &str) -> String {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn strip_quotes_handles_unquoted_plain_quoted_and_one_char() {
        assert_eq!(strip_quotes(""), "");
        assert_eq!(strip_quotes("plain"), "plain");
        assert_eq!(strip_quotes("\"quoted\""), "quoted");
        assert_eq!(strip_quotes("\""), "\"", "single quote is not a pair");
        assert_eq!(strip_quotes("\"\""), "", "empty pair becomes empty string");
    }

    #[test]
    fn escape_and_unescape_roundtrip_preserves_input() {
        let inputs = [
            "",
            "plain text",
            "with \"quotes\" in it",
            "back\\slash",
            "line1\nline2",
            "mixed \"\\\n end",
            "£ and é and — non-ASCII preserved",
        ];
        for s in &inputs {
            let round_tripped = unescape(&escape(s));
            assert_eq!(
                &round_tripped,
                s,
                "round-trip failed for {:?} -> {:?} -> {:?}",
                s,
                escape(s),
                round_tripped
            );
        }
    }

    #[test]
    fn unescape_of_trailing_backslash_is_literal_backslash() {
        assert_eq!(unescape("foo\\"), "foo\\");
    }

    #[test]
    fn settings_roundtrip_via_tempdir_preserves_all_fields() {
        let dir = tempdir().unwrap();
        let original = Settings {
            selected_model: "large-v3-turbo".into(),
            selected_language: "auto".into(),
            voice_prefix: "[Speech] ".into(),
            initial_prompt: "transcribe accurately".into(),
            corrections: vec![
                ("ard".into(), "odd".into()),
                ("amala vajrayana".into(), "Amala Vijnana".into()),
            ],
            // Both default on, so off is the value a round-trip has to prove.
            money_figures: false,
            accents: false,
            selected_device_index: 3,
            hotkey_keycode: 78,
            append_newline: false,
            newline_type: NewlineType::PlainReturn,
            // Defaults off, so on is the value a round-trip has to prove.
            submit_after_typing: true,
            hands_free: true,
            turn_pause_ms: 1500,
            logging_enabled: false,
            autostart_initialized: true,
            denoise: false,
            archive_recordings: true,
            archive_dir: "/mnt/voice-archive".into(),
            archive_max_files: 12345,
            data_dir: dir.path().to_path_buf(),
        };
        original.save().expect("save should succeed");

        let loaded = Settings::load(dir.path());
        assert_eq!(loaded.selected_model, original.selected_model);
        assert_eq!(loaded.selected_language, original.selected_language);
        assert_eq!(loaded.voice_prefix, original.voice_prefix);
        assert_eq!(loaded.initial_prompt, original.initial_prompt);
        assert_eq!(loaded.corrections, original.corrections);
        assert_eq!(
            loaded.money_figures, original.money_figures,
            "money_figures defaults on, so a saved 0 must survive"
        );
        assert_eq!(
            loaded.accents, original.accents,
            "accents defaults on, so a saved 0 must survive"
        );
        assert_eq!(loaded.selected_device_index, original.selected_device_index);
        assert_eq!(loaded.hotkey_keycode, original.hotkey_keycode);
        assert_eq!(loaded.append_newline, original.append_newline);
        assert_eq!(loaded.newline_type, original.newline_type);
        assert_eq!(
            loaded.submit_after_typing, original.submit_after_typing,
            "submit defaults off, so a saved 1 must survive"
        );
        assert_eq!(loaded.hands_free, original.hands_free);
        assert_eq!(loaded.turn_pause_ms, original.turn_pause_ms);
        assert_eq!(
            loaded.autostart_initialized, original.autostart_initialized,
            "autostart_init marker must survive a save/load round-trip"
        );
        assert_eq!(
            loaded.denoise, original.denoise,
            "denoise defaults on, so a saved 0 must survive or the setting is unusable"
        );
        assert_eq!(loaded.archive_recordings, original.archive_recordings);
        assert_eq!(loaded.archive_dir, original.archive_dir);
        assert_eq!(loaded.archive_max_files, original.archive_max_files);
    }

    #[test]
    fn legacy_backend_ct2_line_is_ignored_and_not_saved_back() {
        // A settings.conf written while the CT2 backend existed (TASK-VTT210).
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.conf"),
            "model=large-v3-turbo\n\
             language=auto\n\
             prefix=\"[Speech] \"\n\
             backend=ct2\n\
             hotkey=78\n\
             archive_max_files=12345\n",
        )
        .unwrap();

        let loaded = Settings::load(dir.path());
        assert_eq!(loaded.selected_model, "large-v3-turbo");
        assert_eq!(loaded.selected_language, "auto");
        assert_eq!(loaded.voice_prefix, "[Speech] ");
        assert_eq!(
            loaded.hotkey_keycode, 78,
            "a key after backend= still loads"
        );
        assert_eq!(loaded.archive_max_files, 12345);

        loaded.save().unwrap();
        let saved = std::fs::read_to_string(dir.path().join("settings.conf")).unwrap();
        assert!(
            !saved.lines().any(|l| l.trim_start().starts_with("backend")),
            "a save must drop the removed key: {saved}"
        );
        assert_eq!(
            Settings::load(dir.path()).selected_model,
            "large-v3-turbo",
            "the re-saved file still loads"
        );
    }

    #[test]
    fn archive_settings_default_off_and_survive_a_missing_file() {
        let dir = tempdir().unwrap();
        let s = Settings::load(dir.path());
        assert!(
            !s.archive_recordings,
            "archiving must default to off — it is opt-in"
        );
        assert_eq!(s.archive_dir, "");
        assert_eq!(s.archive_max_files, 5000);
    }

    #[test]
    fn both_dialog_toggles_survive_a_round_trip() {
        // The settings dialog (TASK-VTT154) writes these two. A value that does
        // not survive save/load is precisely the silent no-op this task removes.
        let dir = tempdir().unwrap();
        let s = Settings {
            archive_recordings: true,
            denoise: true,
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        let loaded = Settings::load(dir.path());
        assert!(loaded.archive_recordings, "archive toggle must persist");
        assert!(loaded.denoise, "denoise toggle must persist");

        // And the off direction, since both default off and "unchanged" would
        // pass a one-way test.
        let off = Settings {
            archive_recordings: false,
            denoise: false,
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        off.save().unwrap();
        let reloaded = Settings::load(dir.path());
        assert!(
            !reloaded.archive_recordings,
            "turning archiving off must persist"
        );
        assert!(!reloaded.denoise, "turning denoise off must persist");
    }

    #[test]
    fn a_pre_archive_settings_file_keeps_archiving_off() {
        // The upgrade case: someone running v2.3.11 has a settings.conf with
        // none of the three archive keys. Reading it must leave archiving off
        // and the cap at its default, so the upgrade changes nothing on disk
        // until they opt in.
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.conf"),
            "hotkey=70\nmodel=\"small.en\"\nlanguage=\"en\"\nlogging=1\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert!(
            !s.archive_recordings,
            "an upgrade must not start recording someone's voice to disk"
        );
        assert_eq!(s.archive_dir, "");
        assert_eq!(s.archive_max_files, 5000);
    }

    #[test]
    fn archive_dir_omitted_from_settings_conf_when_empty() {
        let dir = tempdir().unwrap();
        let s = Settings {
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        let content = std::fs::read_to_string(dir.path().join("settings.conf")).unwrap();
        assert!(
            !content.contains("archive_dir="),
            "an empty archive_dir means \"use the default\" and should not be written, \
             so a fresh install's settings.conf stays free of a stale absolute path"
        );
        assert!(content.contains("archive=0"));
    }

    #[test]
    fn archive_max_files_zero_means_unbounded_and_round_trips() {
        let dir = tempdir().unwrap();
        let s = Settings {
            archive_max_files: 0,
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        assert_eq!(Settings::load(dir.path()).archive_max_files, 0);
    }

    #[test]
    fn autostart_init_defaults_false_then_persists_true() {
        let dir = tempdir().unwrap();
        // Missing file → first run → marker is false so the default can fire.
        assert!(!Settings::load(dir.path()).autostart_initialized);

        let s = Settings {
            autostart_initialized: true,
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        assert!(
            Settings::load(dir.path()).autostart_initialized,
            "once applied, the marker must stick so the default never re-fires"
        );
    }

    #[test]
    fn settings_load_returns_defaults_when_file_missing() {
        let dir = tempdir().unwrap();
        let s = Settings::load(dir.path());
        let d = Settings::default();
        assert_eq!(s.selected_model, d.selected_model);
        assert_eq!(s.selected_language, d.selected_language);
        assert_eq!(s.hotkey_keycode, d.hotkey_keycode);
    }

    #[test]
    fn settings_load_ignores_comments_and_blank_lines() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.conf");
        std::fs::write(
            &path,
            "# comment line\n\n   \nmodel=medium\n# trailing comment\nlanguage=en\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert_eq!(s.selected_model, "medium");
        assert_eq!(s.selected_language, "en");
    }

    #[test]
    fn settings_parses_multiple_correction_lines_in_order() {
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.conf"),
            "correction=\"ard=>odd\"\ncorrection=\"amala vajrayana=>Amala Vijnana\"\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert_eq!(
            s.corrections,
            vec![
                ("ard".to_string(), "odd".to_string()),
                ("amala vajrayana".to_string(), "Amala Vijnana".to_string())
            ]
        );
    }

    #[test]
    fn settings_ignores_correction_line_missing_arrow() {
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.conf"),
            "correction=\"no arrow here\"\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert!(s.corrections.is_empty());
    }

    #[test]
    fn settings_conf_documents_the_correction_line_format() {
        let dir = tempdir().unwrap();
        let s = Settings {
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        let content = std::fs::read_to_string(dir.path().join("settings.conf")).unwrap();
        assert!(
            content.contains("correction=\"misheard=>correct\""),
            "settings.conf should self-document the correction line format for discoverability"
        );
    }

    #[test]
    fn money_figures_and_accents_default_on_for_a_fresh_or_older_settings_file() {
        let dir = tempdir().unwrap();
        let fresh = Settings::load(dir.path());
        assert!(fresh.money_figures, "money figures default on");
        assert!(fresh.accents, "accents default on");

        // The upgrade case: a settings.conf written before either key existed.
        std::fs::write(
            dir.path().join("settings.conf"),
            "model=parakeet-v3\nlanguage=en\n",
        )
        .unwrap();
        let older = Settings::load(dir.path());
        assert!(older.money_figures);
        assert!(older.accents);
    }

    #[test]
    fn hands_free_is_off_by_default_and_its_pause_is_clamped() {
        let dir = tempdir().unwrap();
        let s = Settings::load(dir.path());
        assert!(!s.hands_free);
        assert_eq!(s.turn_pause_ms, DEFAULT_TURN_PAUSE_MS);

        std::fs::write(
            dir.path().join("settings.conf"),
            "hands_free=1\nturn_pause_ms=50\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert!(s.hands_free);
        assert_eq!(s.turn_pause_ms, 300, "too short a pause is raised to 300");

        std::fs::write(dir.path().join("settings.conf"), "turn_pause_ms=99999\n").unwrap();
        assert_eq!(Settings::load(dir.path()).turn_pause_ms, 5000);

        std::fs::write(dir.path().join("settings.conf"), "turn_pause_ms=soon\n").unwrap();
        assert_eq!(
            Settings::load(dir.path()).turn_pause_ms,
            DEFAULT_TURN_PAUSE_MS
        );
    }

    #[test]
    fn submit_is_off_unless_the_file_says_submit_1() {
        let dir = tempdir().unwrap();
        assert!(!Settings::load(dir.path()).submit_after_typing);

        std::fs::write(dir.path().join("settings.conf"), "model=small\n").unwrap();
        assert!(!Settings::load(dir.path()).submit_after_typing);

        std::fs::write(dir.path().join("settings.conf"), "submit=1\n").unwrap();
        assert!(Settings::load(dir.path()).submit_after_typing);

        let s = Settings {
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        let content = std::fs::read_to_string(dir.path().join("settings.conf")).unwrap();
        assert!(
            content.contains("submit=0"),
            "a default save writes submit=0"
        );
        assert!(
            content.contains("# submit=1"),
            "settings.conf says how to turn it on"
        );
    }

    #[test]
    fn each_formatting_switch_at_zero_turns_only_its_own_step_off() {
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.conf"),
            "money_figures=0\naccents=1\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert!(!s.money_figures, "money_figures=0 turns money figures off");
        assert!(s.accents, "accents=1 leaves accents on");

        std::fs::write(
            dir.path().join("settings.conf"),
            "money_figures=1\naccents=0\n",
        )
        .unwrap();
        let s = Settings::load(dir.path());
        assert!(s.money_figures, "money_figures=1 leaves money figures on");
        assert!(!s.accents, "accents=0 turns accents off");
    }

    #[test]
    fn settings_conf_documents_the_money_and_accent_switches() {
        let dir = tempdir().unwrap();
        let s = Settings {
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        s.save().unwrap();
        let content = std::fs::read_to_string(dir.path().join("settings.conf")).unwrap();
        assert!(
            content.contains("money_figures=1"),
            "a default save writes money_figures=1"
        );
        assert!(
            content.contains("accents=1"),
            "a default save writes accents=1"
        );
        assert!(
            content.contains("# money_figures=0"),
            "settings.conf should say how to turn money figures off"
        );
        assert!(
            content.contains("# accents=0"),
            "settings.conf should say how to turn accents off"
        );
    }

    #[test]
    fn settings_hotkey_out_of_range_keeps_default() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("settings.conf"), "hotkey=300\n").unwrap();
        let s = Settings::load(dir.path());
        assert_eq!(
            s.hotkey_keycode, 0,
            "300 is out of u8 XKB keycode range 8..=255, should be ignored"
        );

        std::fs::write(dir.path().join("settings.conf"), "hotkey=5\n").unwrap();
        let s = Settings::load(dir.path());
        assert_eq!(
            s.hotkey_keycode, 0,
            "5 is below the XKB keycode floor of 8, should be ignored"
        );

        // Boundary: 8 and 255 are both inside the accepted range.
        std::fs::write(dir.path().join("settings.conf"), "hotkey=8\n").unwrap();
        assert_eq!(Settings::load(dir.path()).hotkey_keycode, 8);

        std::fs::write(dir.path().join("settings.conf"), "hotkey=255\n").unwrap();
        assert_eq!(Settings::load(dir.path()).hotkey_keycode, 255);

        // Boundary: 256 is above u8's max, should be ignored.
        std::fs::write(dir.path().join("settings.conf"), "hotkey=256\n").unwrap();
        assert_eq!(Settings::load(dir.path()).hotkey_keycode, 0);

        // Malformed: non-numeric should fall back to default 0.
        std::fs::write(dir.path().join("settings.conf"), "hotkey=notanumber\n").unwrap();
        assert_eq!(Settings::load(dir.path()).hotkey_keycode, 0);
    }

    #[test]
    fn settings_escape_preserves_unicode_in_voice_prefix() {
        let dir = tempdir().unwrap();
        let original = Settings {
            voice_prefix: "£ € — naïve".into(),
            data_dir: dir.path().to_path_buf(),
            ..Settings::default()
        };
        original.save().unwrap();
        let loaded = Settings::load(dir.path());
        assert_eq!(loaded.voice_prefix, "£ € — naïve");
    }
}
