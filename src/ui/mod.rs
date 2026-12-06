#![allow(unused_imports)]

pub mod native_window;
pub use native_window::show_native_window;

/// Truncate a name in the middle instead of at the end.
///
/// Episode files usually differ only in their tail ("... - 07.mkv"), so
/// cutting the end off made every row look like the same file.
pub fn safe_truncate_middle(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    if max_chars <= 4 {
        return s.chars().take(max_chars).collect();
    }
    let budget = max_chars - 3;
    let tail_len = (budget + 1) / 2;
    let head_len = budget - tail_len;

    let chars: Vec<char> = s.chars().collect();
    let mut head: String = chars[..head_len].iter().collect();
    // Prefer to break at a word boundary so the head does not end mid-word.
    if let Some(sp) = head.rfind(' ') {
        if sp > head_len / 2 {
            head.truncate(sp);
        }
    }
    let tail: String = chars[count - tail_len..].iter().collect();
    format!("{}...{}", head, tail)
}

pub mod music_view;
pub use music_view::MusicBackgroundView;
pub mod audio_meter;
pub use audio_meter::*;
pub mod bookmark_overlay;
pub mod bookmark_studio;
pub mod capture_dialog;
pub mod control_panel;
pub mod controls;
pub mod file_navigator;
pub mod icons;
pub mod jump_time_dialog;
pub use jump_time_dialog::JumpTimeDialog;
pub mod library_view;
pub mod lyrics_overlay;
pub mod mediainfo_dialog;
pub mod menu;
pub mod network_browser_dialog;
pub mod osd;
pub mod parametric_eq_dialog;
pub mod pip_mode;
pub mod playlist_panel;
pub mod preferences_dialog;
pub mod shortcuts_dialog;
pub mod stream_url_dialog;
pub mod subtitle_convert_dialog;
pub mod ai_dub_dialog;
pub mod subtitle_explorer;
pub mod theme;
pub mod titlebar;
pub mod toast;
pub mod visualizer;
pub mod seek_preview;
pub use seek_preview::*;

pub use bookmark_overlay::BookmarkOverlay;
pub use bookmark_studio::BookmarkStudioDialog;
pub use capture_dialog::CaptureDialog;
pub use control_panel::ControlPanel;
pub use controls::ControlBar;
pub use file_navigator::FileNavigatorSidebar;
pub use icons::Icons;
pub use library_view::LibraryView;
pub use lyrics_overlay::LyricsOverlay;
pub use mediainfo_dialog::MediaInfoDialog;
pub use menu::VortexMenu;
pub use network_browser_dialog::NetworkBrowserDialog;
pub use osd::OsdEngine;
pub use parametric_eq_dialog::ParametricEqDialog;
pub use pip_mode::PipModeView;
pub use playlist_panel::PlaylistPanel;
pub use preferences_dialog::PreferencesDialog;
pub use shortcuts_dialog::ShortcutsDialog;
pub use stream_url_dialog::StreamUrlDialog;
pub use subtitle_convert_dialog::SubtitleConvertDialog;
pub use ai_dub_dialog::AiDubDialog;
pub use subtitle_explorer::SubtitleExplorerDialog;
pub use theme::{ThemeMode, VortexTheme};
pub use titlebar::TitleBar;
pub use toast::ToastManager;
pub use visualizer::{VisualizerMode, VisualizerSuite};

pub mod record_dialog;
pub mod contact_sheet_dialog;
pub use record_dialog::StreamRecordDialog;
pub use contact_sheet_dialog::ContactSheetDialog;

pub mod gif_maker_dialog;
pub mod device_capture_dialog;
pub mod subtitle_lookup_dialog;
pub use gif_maker_dialog::GifMakerDialog;
pub use device_capture_dialog::DeviceCaptureDialog;
pub use subtitle_lookup_dialog::SubtitleLookupDialog;

pub mod taskbar;
pub use taskbar::TaskbarIntegration;

pub mod shader_studio_dialog;
pub mod broadcast_dialog;
pub mod auto_skip_dialog;

pub use shader_studio_dialog::ShaderStudioDialog;
pub use broadcast_dialog::BroadcastDialog;
pub use auto_skip_dialog::AutoSkipDialog;

pub mod stereo_3d_dialog;
pub mod karaoke_studio_dialog;
pub mod subtitle_studio_dialog;
pub mod screen_capture_dialog;
pub mod iptv_guide_dialog;
pub mod logo_watermark_dialog;

pub mod disc_navigation_dialog;
pub mod web_remote_dialog;
pub mod zoom_magnifier_dialog;
pub mod radio_directory_dialog;
pub mod damaged_file_repair_dialog;
pub mod binaural_crossfeed_dialog;
pub mod video_wall_matrix_dialog;
pub mod chapter_marker_dialog;

pub use stereo_3d_dialog::{Stereo3dDialog, Stereo3dPreset};
pub use karaoke_studio_dialog::KaraokeStudioDialog;
pub use subtitle_studio_dialog::{SubtitleCue, SubtitleStudioDialog};
pub use screen_capture_dialog::{CaptureSourceType, ScreenCaptureDialog};
pub use iptv_guide_dialog::IptvGuideDialog;
pub use logo_watermark_dialog::{LogoWatermarkDialog, WatermarkPosition};
pub use disc_navigation_dialog::{DiscNavigationDialog, DiscTitleInfo};
pub use web_remote_dialog::WebRemoteDialog;
pub use zoom_magnifier_dialog::ZoomMagnifierDialog;
pub use radio_directory_dialog::{RadioDirectoryDialog, RadioStation};
pub use damaged_file_repair_dialog::DamagedFileRepairDialog;
pub use binaural_crossfeed_dialog::{BinauralCrossfeedDialog, CrossfeedPreset};
pub use video_wall_matrix_dialog::VideoWallMatrixDialog;
pub use chapter_marker_dialog::{ChapterEntry, ChapterMarkerDialog};

pub mod audio_compressor_dialog;
pub mod video_crop_dialog;
pub mod goto_frame_dialog;
pub mod playback_history_dialog;
pub mod deinterlace_dialog;

pub use audio_compressor_dialog::{AudioCompressorDialog, CompressorPreset};
pub use video_crop_dialog::{CropPreset, VideoCropDialog};
pub use goto_frame_dialog::GotoFrameDialog;
pub use playback_history_dialog::{HistoryEntry, PlaybackHistoryDialog};
pub use deinterlace_dialog::{DeinterlaceDialog, DeinterlaceMode};

pub mod ab_repeat_dialog;
pub mod boss_key_dialog;
pub mod motion_interpolation_dialog;
pub mod color_lut_dialog;

pub use ab_repeat_dialog::AbRepeatDialog;
pub use boss_key_dialog::{BossKeyAction, BossKeyDialog};
pub use motion_interpolation_dialog::{InterpolationAlgorithm, MotionInterpolationDialog};
pub use color_lut_dialog::{ColorLutDialog, LutPreset};

pub mod ai_audio_dialog;
pub mod loudness_radar_dialog;

pub use ai_audio_dialog::{AiAudioDialog, AiAudioFilterMode};
pub use loudness_radar_dialog::{LoudnessRadarDialog, LoudnessStandard};

pub mod cinema_matte_dialog;
pub mod motion_vector_inspector_dialog;
pub mod pitch_formant_dialog;

pub use cinema_matte_dialog::{CinemaMatteDialog, CinemaMattePreset};
pub use motion_vector_inspector_dialog::{MotionVectorInspectorDialog, VectorVisualizationMode};
pub use pitch_formant_dialog::{PitchFormantDialog, PitchKeyPreset};

pub mod sleep_timer_dialog;
pub use sleep_timer_dialog::SleepTimerDialog;

pub mod update_dialog;
pub use update_dialog::UpdateDialog;

pub mod surround_eq_dialog;
pub use surround_eq_dialog::{SurroundEqDialog, SurroundTab};

pub mod stats_for_nerds;
pub use stats_for_nerds::StatsForNerdsDialog;
