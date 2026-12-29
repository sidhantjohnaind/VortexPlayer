use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackCompletionAction {
    DoNothing,
    PausePlayback,
    ExitPlayer,
    SleepPc,
    HibernatePc,
    ShutdownPc,
}

impl PlaybackCompletionAction {
    pub fn label(&self) -> &'static str {
        match self {
            Self::DoNothing => "Do Nothing",
            Self::PausePlayback => "Pause Playback",
            Self::ExitPlayer => "Close VortexPlayer",
            Self::SleepPc => "Put PC to Sleep",
            Self::HibernatePc => "Hibernate PC",
            Self::ShutdownPc => "Shut Down PC",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::DoNothing => "⏸",
            Self::PausePlayback => "⏸",
            Self::ExitPlayer => "⏻",
            Self::SleepPc => "🌙",
            Self::HibernatePc => "💤",
            Self::ShutdownPc => "🛑",
        }
    }
}

pub struct SleepTimerEngine {
    pub active: bool,
    pub target_duration: Duration,
    pub started_at: Instant,
    pub completion_action: PlaybackCompletionAction,
    pub trigger_on_playlist_end: bool,
}

impl Default for SleepTimerEngine {
    fn default() -> Self {
        Self {
            active: false,
            target_duration: Duration::from_secs(1800), // 30 mins
            started_at: Instant::now(),
            completion_action: PlaybackCompletionAction::PausePlayback,
            trigger_on_playlist_end: false,
        }
    }
}

impl SleepTimerEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, minutes: u64, action: PlaybackCompletionAction) {
        self.active = true;
        self.target_duration = Duration::from_secs(minutes.saturating_mul(60));
        self.started_at = Instant::now();
        self.completion_action = action;
        self.trigger_on_playlist_end = false;
    }

    pub fn start_at_playlist_end(&mut self, action: PlaybackCompletionAction) {
        self.active = true;
        self.completion_action = action;
        self.trigger_on_playlist_end = true;
        self.started_at = Instant::now();
    }

    pub fn cancel(&mut self) {
        self.active = false;
        self.trigger_on_playlist_end = false;
    }

    pub fn is_expired(&self) -> bool {
        if !self.active {
            return false;
        }
        if self.trigger_on_playlist_end {
            false // handled by playlist completion check
        } else {
            self.started_at.elapsed() >= self.target_duration
        }
    }

    pub fn remaining(&self) -> Option<Duration> {
        if !self.active || self.trigger_on_playlist_end {
            None
        } else {
            let elapsed = self.started_at.elapsed();
            if elapsed >= self.target_duration {
                Some(Duration::ZERO)
            } else {
                Some(self.target_duration - elapsed)
            }
        }
    }

    pub fn progress(&self) -> f32 {
        if !self.active || self.trigger_on_playlist_end {
            0.0
        } else {
            let elapsed = self.started_at.elapsed().as_secs_f32();
            let total = self.target_duration.as_secs_f32();
            if total > 0.0 {
                (elapsed / total).clamp(0.0, 1.0)
            } else {
                1.0
            }
        }
    }

    pub fn execute_system_action(&self) {
        match self.completion_action {
            PlaybackCompletionAction::DoNothing
            | PlaybackCompletionAction::PausePlayback
            | PlaybackCompletionAction::ExitPlayer => {
                // ExitPlayer is handled by the UI loop via ViewportCommand::Close
                // so config, history, tray, and OpenGL/mpv resources shut down cleanly.
            }
            PlaybackCompletionAction::SleepPc => {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("rundll32.exe")
                        .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                        .creation_flags(0x08000000)
                        .spawn();
                }
                #[cfg(target_os = "macos")]
                {
                    let _ = std::process::Command::new("pmset").arg("sleepnow").spawn();
                }
                #[cfg(all(unix, not(target_os = "macos")))]
                {
                    let mut cmd = std::process::Command::new("systemctl");
                    crate::platform::strip_appimage_env(&mut cmd);
                    if cmd.arg("suspend").spawn().is_err() {
                        let mut fb = std::process::Command::new("loginctl");
                        crate::platform::strip_appimage_env(&mut fb);
                        let _ = fb.arg("suspend").spawn();
                    }
                }
            }
            PlaybackCompletionAction::HibernatePc => {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("shutdown.exe")
                        .args(["/h"])
                        .creation_flags(0x08000000)
                        .spawn();
                }
                #[cfg(target_os = "macos")]
                {
                    let _ = std::process::Command::new("pmset").arg("sleepnow").spawn();
                }
                #[cfg(all(unix, not(target_os = "macos")))]
                {
                    let mut cmd = std::process::Command::new("systemctl");
                    crate::platform::strip_appimage_env(&mut cmd);
                    if cmd.arg("hibernate").spawn().is_err() {
                        let mut fb = std::process::Command::new("loginctl");
                        crate::platform::strip_appimage_env(&mut fb);
                        let _ = fb.arg("hibernate").spawn();
                    }
                }
            }
            PlaybackCompletionAction::ShutdownPc => {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("shutdown.exe")
                        .args(["/s", "/t", "30"])
                        .creation_flags(0x08000000)
                        .spawn();
                }
                #[cfg(target_os = "macos")]
                {
                    let _ = std::process::Command::new("osascript")
                        .args(["-e", "tell app \"System Events\" to shut down"])
                        .spawn();
                }
                #[cfg(all(unix, not(target_os = "macos")))]
                {
                    let mut cmd = std::process::Command::new("shutdown");
                    crate::platform::strip_appimage_env(&mut cmd);
                    if cmd.args(["-h", "+1"]).spawn().is_err() {
                        let mut fb = std::process::Command::new("systemctl");
                        crate::platform::strip_appimage_env(&mut fb);
                        let _ = fb.arg("poweroff").spawn();
                    }
                }
            }
        }
    }
}
