//! Silence the read-aloud tray app when recording starts.
//!
//! The read-aloud tray app reads
//! jobs from `~/.cache/tts/jobs/` and stops whatever it is saying when a file
//! named `.stop` appears there. Writing that file the moment the record key
//! goes down means the microphone never hears the speakers: you can cut a
//! spoken reply off just by starting to talk, as in a conversation.
//!
//! Nothing is written unless the jobs folder already exists, so a machine
//! without the tray app sees no new files.

use std::path::{Path, PathBuf};

/// The tray app's jobs folder under `home`.
pub fn jobs_dir(home: &Path) -> PathBuf {
    home.join(".cache").join("tts").join("jobs")
}

/// Ask the tray app under `home` to stop speaking. Returns true when the stop
/// file was written, false when there is no tray app folder or the write failed.
pub fn request_stop(home: &Path) -> bool {
    let dir = jobs_dir(home);
    if !dir.is_dir() {
        return false;
    }
    std::fs::write(dir.join(".stop"), b"").is_ok()
}

/// The file the tray app keeps while it is speaking.
pub fn speaking_file(home: &Path) -> PathBuf {
    home.join(".cache").join("tts").join("speaking")
}

/// True while the read-aloud app under `home` is speaking.
pub fn is_speaking(home: &Path) -> bool {
    speaking_file(home).exists()
}

/// [`request_stop`] for the current user's home folder.
pub fn stop_speaking() {
    if let Some(home) = dirs::home_dir() {
        if request_stop(&home) {
            crate::vtt_log!("Asked the read-aloud app to stop speaking");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_stop_file_when_the_tray_folder_exists() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(jobs_dir(home.path())).unwrap();
        assert!(request_stop(home.path()));
        assert!(jobs_dir(home.path()).join(".stop").exists());
    }

    #[test]
    fn writes_nothing_without_the_tray_app() {
        let home = tempfile::tempdir().unwrap();
        assert!(!request_stop(home.path()));
        assert!(!home.path().join(".cache").exists());
    }

    #[test]
    fn speaking_follows_the_tray_apps_file() {
        let home = tempfile::tempdir().unwrap();
        assert!(!is_speaking(home.path()));
        std::fs::create_dir_all(speaking_file(home.path()).parent().unwrap()).unwrap();
        std::fs::write(speaking_file(home.path()), b"").unwrap();
        assert!(is_speaking(home.path()));
    }

    #[test]
    fn a_second_stop_is_harmless() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(jobs_dir(home.path())).unwrap();
        assert!(request_stop(home.path()));
        assert!(request_stop(home.path()));
    }
}
