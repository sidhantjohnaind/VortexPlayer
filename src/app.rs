//! app.rs — VertexPlayer Main Application Struct & UI Orchestration.

use crate::bookmark::{format_time, BookmarkManager};
use crate::config::{AppConfig, DoubleClickAction, PlaylistEndAction};
use crate::engine::{MediaStats, Player};
use crate::playlist::scanner::{self, is_media_file, is_subtitle_file};
use crate::playlist::Playlist;
use crate::subtitles::SamiParser;
use crate::ui::*;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Default, Clone)]
struct MpvDownloadState {
    is_downloading: bool,
    progress_frac: f32,
    status: String,
    error: Option<String>,
    done_ok: bool,
}

pub struct VortexApp {
    smtc: crate::engine::SmtcEngine,
    shader_studio: ShaderStudioDialog,
    broadcast_dialog: BroadcastDialog,

    taskbar: TaskbarIntegration,
    gif_maker: GifMakerDialog,
    device_capture: DeviceCaptureDialog,
    subtitle_lookup: SubtitleLookupDialog,

    record_dialog: StreamRecordDialog,
    contact_sheet_dialog: ContactSheetDialog,

    pub stereo_3d_dialog: Stereo3dDialog,
    pub karaoke_studio: KaraokeStudioDialog,
    pub subtitle_studio: SubtitleStudioDialog,
    pub screen_capture: ScreenCaptureDialog,
    pub iptv_guide: IptvGuideDialog,
    pub logo_watermark: LogoWatermarkDialog,
    pub disc_nav: DiscNavigationDialog,
    pub web_remote: WebRemoteDialog,
    pub zoom_magnifier: ZoomMagnifierDialog,
    pub radio_directory: RadioDirectoryDialog,
    pub damaged_file_repair: DamagedFileRepairDialog,
    pub binaural_crossfeed: BinauralCrossfeedDialog,
    pub video_wall_matrix: VideoWallMatrixDialog,
    pub chapter_marker_dialog: ChapterMarkerDialog,
    pub audio_compressor: AudioCompressorDialog,
    pub video_crop: VideoCropDialog,
    pub goto_frame: GotoFrameDialog,
    pub playback_history: PlaybackHistoryDialog,
    pub deinterlace_dialog: DeinterlaceDialog,
    pub ab_repeat_dialog: AbRepeatDialog,
    pub boss_key_dialog: BossKeyDialog,
    pub motion_interpolation: MotionInterpolationDialog,
    pub color_lut_dialog: ColorLutDialog,
    pub ai_audio: AiAudioDialog,
    pub loudness_radar: LoudnessRadarDialog,
    pub cinema_matte: CinemaMatteDialog,
    pub motion_vector_inspector: MotionVectorInspectorDialog,
    pub pitch_formant: PitchFormantDialog,
    pub shortcuts_dialog: ShortcutsDialog,
    pub discord_rpc: crate::engine::DiscordRpcClient,

    player: Result<Arc<Player>, String>,
    pub video_surface: Arc<Mutex<crate::engine::VideoSurface>>,








    pub playlist: Arc<Mutex<Playlist>>,

    config: AppConfig,
    bookmark_mgr: BookmarkManager,
    osd: OsdEngine,
    toast: ToastManager,
    control_panel: ControlPanel,
    preferences_dialog: PreferencesDialog,
    peq_dialog: ParametricEqDialog,
    library_view: LibraryView,
    library: crate::library::MediaLibrary,
    ipc_server: crate::engine::IpcServer,
    capture_dialog: CaptureDialog,
    capture_config: crate::capture::CaptureConfig,
    burst_engine: crate::capture::BurstCaptureEngine,
    last_burst_capture_time: Option<std::time::Instant>,
    visualizer: VisualizerSuite,
    lyrics_overlay: LyricsOverlay,
    mediainfo_dialog: MediaInfoDialog,
    show_mediainfo_dialog: bool,
    network_browser: NetworkBrowserDialog,
    bookmark_studio: BookmarkStudioDialog,
    subtitle_explorer: SubtitleExplorerDialog,
    file_navigator: FileNavigatorSidebar,
    sleep_timer: crate::engine::SleepTimerEngine,
    pip_mode: PipModeView,
    music_view: MusicBackgroundView,
    stream_url_dialog: StreamUrlDialog,
    track_priority: crate::engine::TrackPriorityConfig,
    last_priority_track_path: String,
    auto_skip_dialog: AutoSkipDialog,
    jasp: crate::jasp::JaspRuntimeState,
    show_playlist: bool,
    show_control_panel: bool,
    show_preferences: bool,
    show_peq_dialog: bool,
    show_jump_time_dialog: bool,
    jump_time_dialog: JumpTimeDialog,
    pub show_sleep_timer_dialog: bool,
    pub sleep_timer_dialog: SleepTimerDialog,
    pub show_update_dialog: bool,
    pub update_dialog: UpdateDialog,
    pub show_surround_eq_dialog: bool,
    pub surround_eq_dialog: SurroundEqDialog,
    subtitle_convert_dialog: crate::ui::SubtitleConvertDialog,
    ai_dub_dialog: crate::ui::AiDubDialog,
    show_library_view: bool,
    show_bookmark_overlay: bool,
    show_capture_dialog: bool,
    show_stream_url_dialog: bool,
    show_main_menu: bool,
    show_audio_channels_popup: bool,
    audio_channels_popup_pos: Option<Pos2>,
    show_speed_popup: bool,
    speed_popup_pos: Option<Pos2>,
    menu_anchor_pos: Option<(i32, i32)>,
    menu_position: Option<Pos2>,
    show_remaining_time: bool,
    show_about_dialog: bool,
    show_mpv_missing_popup: bool,
    mpv_download: Arc<Mutex<MpvDownloadState>>,
    is_fullscreen: bool,
    pre_fullscreen_rect: Option<egui::Rect>,
    #[cfg(windows)]
    pre_fullscreen_win32_rect: Option<windows_sys::Win32::Foundation::RECT>,
    pre_fullscreen_maximized: bool,
    pre_fullscreen_was_workarea: bool,
    last_windowed_rect: Option<egui::Rect>,
    restore_frames_pending: u8,
    attached_hwnd: bool,
    window_revealed: bool,
    parent_hwnd: isize,
    child_hwnd: isize,
    last_saved_time_pos: f64,
    prev_was_playing: bool,
    is_loading_media: bool,
    media_load_start: std::time::Instant,
    last_opened_path: Option<PathBuf>,
    last_opened_time: std::time::Instant,
    load_generation: Arc<std::sync::atomic::AtomicU64>,
    pending_resume: Option<(String, f64)>,
    pending_resume_seek_at: Option<std::time::Instant>,
    pending_resume_attempts: u8,
    /// Recent/history entry waiting for the load to prove successful.
    ///
    /// Opening a file is not proof that it can be played. Recording it eagerly
    /// listed corrupt or missing files in "Recently Played" and inflated their
    /// watch count on every failed attempt. Commit on first successful playback
    /// instead (see `commit_pending_history`).
    pending_history_record: Option<(String, f64)>,
    pending_audio_track: Option<(String, i64)>,
    pending_subtitle_track: Option<(String, i64)>,
    /// File whose subtitles were switched off - mpv would otherwise pick a
    /// subtitle track again when the file is loaded.
    pending_subtitle_off: Option<String>,
    last_mouse_activity: std::time::Instant,
    last_maximize_time: std::time::Instant,
    last_fullscreen_change: std::time::Instant,
    last_mouse_pos: Option<Pos2>,
    is_top_hovered: bool,
    is_bottom_hovered: bool,
    pub pending_initial_file: Option<PathBuf>,
    pub global_hotkeys: crate::platform::GlobalHotkeyManager,
    folder_scan_receiver: Option<std::sync::mpsc::Receiver<Vec<PathBuf>>>,
    neighbor_scan_receiver: Option<std::sync::mpsc::Receiver<Vec<PathBuf>>>,
    last_video_rect: Rect,
    active_popup_rects: Vec<Rect>,
    menu_opened_frame: u64,
    frame_counter: u64,
    last_viewport_size: Option<Vec2>,
    seek_preview: crate::ui::SeekPreviewEngine,
    pub drawer_tab: crate::ui::playlist_panel::DrawerTab,
    pub drawer_browser_dir: PathBuf,
    pub drawer_browser_search: String,
    pub drawer_sub_search: String,
    intro_segment_key: Option<String>,
    intro_btn_shown_at: Option<std::time::Instant>,
    intro_last_time_pos: f64,
    last_skipped_chapter_index: Option<i64>,
    has_initial_centered: bool,
    pub pending_auto_fit_video: Option<String>,
    // Modern UX: Hold-to-2x Speed & Ripple Seek
    pub speed_hold_active: bool,
    pub speed_hold_original: f64,
    pub space_press_start: Option<std::time::Instant>,
    pub ripple_seek: Option<RippleSeekState>,
    // Frame drop telemetry and debug logging
    pub last_logged_dropped_frames: i64,
    pub last_heartbeat_log_time: std::time::Instant,
    pub debug_log_entries: std::collections::VecDeque<String>,
    pub show_debug_log_dialog: bool,
    pub stats_for_nerds: crate::ui::StatsForNerdsDialog,
    pub has_handled_eof: bool,
    pub media_closed_this_frame: bool,
    pending_delete_confirm: Option<PathBuf>,
    /// Last inputs that produced a crop-policy decision:
    /// (aspect mode, auto-crop flag, fullscreen/maximized).
    /// A change in any of them re-applies the policy to mpv.
    last_crop_policy: (String, bool, bool),
    /// Last track selection persisted for the current file, so the per-file
    /// settings are kept up to date even if the app is killed mid-playback.
    last_persisted_track_path: String,
    last_persisted_audio_track: i64,
    last_persisted_subtitle_track: i64,
    prev_always_on_top: bool,
    allow_close_to_exit: bool,
    last_tray_tooltip: String,
    last_tray_enabled: bool,
}

const TOP_BAR_HEIGHT: f32 = 32.0;

#[derive(Clone, Debug)]
pub struct RippleSeekState {
    pub is_forward: bool,
    pub start_time: std::time::Instant,
    pub accumulated_seconds: f64,
}



#[cfg(windows)]
static PARENT_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Get the window's local client rectangle in logical points, guaranteed to start at (0, 0)
fn get_window_client_rect(ctx: &egui::Context) -> Rect {
    ctx.input(|i| {
        if let Some(r) = i.raw.screen_rect {
            Rect::from_min_size(Pos2::ZERO, r.size())
        } else if let Some(r) = i.viewport().inner_rect {
            Rect::from_min_size(Pos2::ZERO, r.size())
        } else {
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0))
        }
    })
}

// Fullscreen controls are overlays, not layout panels. Keeping them out of
// egui's panel layout prevents revealing either edge bar from changing the
// video/music canvas size or aspect ratio.
fn show_top_control_surface(
    _ui: &mut egui::Ui,
    ctx: &egui::Context,
    _fullscreen: bool,
    screen_w: f32,
    _screen_h: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    // Always use Foreground Area so panels paint ON TOP of the mpv video render
    // (mpv_render_context_render writes directly to fbo=0, overwriting normal Background layers)
    egui::Area::new(egui::Id::new("vortex_top_controls"))
        .fixed_pos(Pos2::ZERO)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.allocate_ui(Vec2::new(screen_w, TOP_BAR_HEIGHT), |ui| {
                ui.set_width(screen_w);
                egui::Frame::new()
                    .fill(Color32::from_rgb(18, 18, 20))
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::ZERO)
                    .show(ui, |ui| {
                        ui.set_width(screen_w);
                        add_contents(ui);
                    });
            });
        });
}

fn show_bottom_control_surface(
    _ui: &mut egui::Ui,
    ctx: &egui::Context,
    _fullscreen: bool,
    screen_w: f32,
    screen_h: f32,
    bar_height: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    // Always use Foreground Area so panels paint ON TOP of the mpv video render
    let top_y = (screen_h - bar_height).max(0.0);
    egui::Area::new(egui::Id::new("vortex_bottom_controls"))
        .fixed_pos(Pos2::new(0.0, top_y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.allocate_ui(Vec2::new(screen_w, bar_height), |ui| {
                ui.set_width(screen_w);
                egui::Frame::new()
                    .fill(Color32::from_rgb(20, 21, 26))
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::ZERO)
                    .show(ui, |ui| {
                        ui.set_width(screen_w);
                        add_contents(ui);
                    });
            });
        });
}

impl VortexApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_files: Vec<PathBuf>,
        is_primary_instance: bool,
    ) -> Self {
        crate::log_step("6a. entering VortexApp::new");
        let config = AppConfig::load();
        let initial_file = initial_files.first().cloned();
        let extra_initial_files: Vec<PathBuf> = initial_files.into_iter().skip(1).collect();
        VortexTheme::apply(&cc.egui_ctx, config.theme_mode);
        crate::platform::set_window_corner_style(&config.window_corner_style);

        #[cfg(target_os = "linux")]
        {
            use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
            if let Ok(dh) = cc.display_handle() {
                if let RawDisplayHandle::Wayland(w) = dh.as_raw() {
                    crate::platform::start_wayland_dnd(w.display.as_ptr() as usize, cc.egui_ctx.clone());
                }
            }
        }

        let playlist = Arc::new(Mutex::new(Playlist::new()));
        let bookmark_mgr = BookmarkManager::new();
        let player = Self::init_player(&config, &cc.egui_ctx);
        let show_mpv_missing_popup = player.is_err();
        if let Err(ref e) = player {
            eprintln!("⚠️ VortexPlayer Player initialization error: {}", e);
        }

        let track_priority = crate::engine::TrackPriorityConfig::from_config(&config);

        let mut app = Self {
            smtc: crate::engine::SmtcEngine::new(),
            shader_studio: ShaderStudioDialog::new(),
            broadcast_dialog: BroadcastDialog::new(),

            taskbar: TaskbarIntegration::new(),
            gif_maker: GifMakerDialog::new(),
            device_capture: DeviceCaptureDialog::new(),
            subtitle_lookup: SubtitleLookupDialog::new(),

            record_dialog: StreamRecordDialog::new(),
            contact_sheet_dialog: ContactSheetDialog::new(),

            stereo_3d_dialog: Stereo3dDialog::new(),
            karaoke_studio: KaraokeStudioDialog::new(),
            subtitle_studio: SubtitleStudioDialog::new(),
            screen_capture: ScreenCaptureDialog::new(),
            iptv_guide: IptvGuideDialog::new(),
            logo_watermark: LogoWatermarkDialog::new(),
            disc_nav: DiscNavigationDialog::new(),
            web_remote: WebRemoteDialog::new(),
            zoom_magnifier: ZoomMagnifierDialog::new(),
            radio_directory: RadioDirectoryDialog::new(),
            damaged_file_repair: DamagedFileRepairDialog::new(),
            binaural_crossfeed: BinauralCrossfeedDialog::new(),
            video_wall_matrix: VideoWallMatrixDialog::new(),
            chapter_marker_dialog: ChapterMarkerDialog::new(),
            audio_compressor: AudioCompressorDialog::new(),
            video_crop: VideoCropDialog::new(),
            goto_frame: GotoFrameDialog::new(),
            playback_history: PlaybackHistoryDialog::new(),
            deinterlace_dialog: DeinterlaceDialog::new(),
            ab_repeat_dialog: AbRepeatDialog::new(),
            boss_key_dialog: BossKeyDialog::new(),
            motion_interpolation: MotionInterpolationDialog::new(),
            color_lut_dialog: ColorLutDialog::new(),
            ai_audio: AiAudioDialog::new(),
            loudness_radar: LoudnessRadarDialog::new(),
            cinema_matte: CinemaMatteDialog::new(),
            motion_vector_inspector: MotionVectorInspectorDialog::new(),
            pitch_formant: PitchFormantDialog::new(),
            shortcuts_dialog: ShortcutsDialog::new(),
            discord_rpc: crate::engine::DiscordRpcClient::new(),

            player,








            playlist,
            prev_always_on_top: config.always_on_top,
            allow_close_to_exit: false,
            last_tray_tooltip: String::new(),
            last_tray_enabled: config.system_tray_enabled,
            config,
            bookmark_mgr,
            osd: OsdEngine::new(),
            toast: ToastManager::new(),
            control_panel: ControlPanel::new(),
            preferences_dialog: PreferencesDialog::new(),
            peq_dialog: ParametricEqDialog::new(),
            library_view: LibraryView::new(),
            library: crate::library::MediaLibrary::new(),
            ipc_server: {
                let srv = crate::engine::IpcServer::start_with_ipc(is_primary_instance);
                srv.set_repaint_ctx(cc.egui_ctx.clone());
                srv
            },
            show_peq_dialog: false,
            show_jump_time_dialog: false,
            jump_time_dialog: JumpTimeDialog::new(),
            show_sleep_timer_dialog: false,
            sleep_timer_dialog: SleepTimerDialog::new(),
            show_update_dialog: false,
            update_dialog: UpdateDialog::new(),
            show_surround_eq_dialog: false,
            surround_eq_dialog: SurroundEqDialog::new(),
            show_library_view: false,
            capture_dialog: CaptureDialog::new(),
            capture_config: crate::capture::CaptureConfig::default(),
            burst_engine: crate::capture::BurstCaptureEngine::new(),
            last_burst_capture_time: None,
            visualizer: VisualizerSuite::new(),
            lyrics_overlay: LyricsOverlay::new(),
            mediainfo_dialog: MediaInfoDialog::new(),
            show_mediainfo_dialog: false,
            network_browser: NetworkBrowserDialog::new(),
            bookmark_studio: BookmarkStudioDialog::new(),
            subtitle_explorer: SubtitleExplorerDialog::new(),
            file_navigator: FileNavigatorSidebar::new(),
            sleep_timer: crate::engine::SleepTimerEngine::new(),
            pip_mode: PipModeView::new(),
            music_view: MusicBackgroundView::new(),
            stream_url_dialog: StreamUrlDialog::new(),
            subtitle_convert_dialog: crate::ui::SubtitleConvertDialog::new(),
            ai_dub_dialog: crate::ui::AiDubDialog::new(),
            track_priority,
            last_priority_track_path: String::new(),
            auto_skip_dialog: AutoSkipDialog::new(),
            jasp: crate::jasp::JaspRuntimeState::new(),
            show_playlist: false,
            show_control_panel: false,
            show_preferences: false,
            show_bookmark_overlay: false,
            show_capture_dialog: false,
            show_stream_url_dialog: false,
            show_main_menu: false,
            show_audio_channels_popup: false,
            audio_channels_popup_pos: None,
            show_speed_popup: false,
            speed_popup_pos: None,
            menu_anchor_pos: None,
            menu_position: None,
            show_remaining_time: false,
            show_about_dialog: false,
            show_mpv_missing_popup,
            mpv_download: Arc::new(Mutex::new(MpvDownloadState::default())),
            is_fullscreen: false,
            pre_fullscreen_rect: None,
            #[cfg(windows)]
            pre_fullscreen_win32_rect: None,
            pre_fullscreen_maximized: false,
            pre_fullscreen_was_workarea: false,
            last_windowed_rect: None,
            restore_frames_pending: 0,
            attached_hwnd: false,
            window_revealed: cfg!(not(windows)),
            parent_hwnd: 0,
            child_hwnd: 0,
            last_saved_time_pos: 0.0,
            prev_was_playing: false,
            is_loading_media: false,
            media_load_start: std::time::Instant::now(),
            last_opened_path: None,
            last_opened_time: std::time::Instant::now() - std::time::Duration::from_secs(10),
            load_generation: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            pending_resume: None,
            pending_resume_seek_at: None,
            pending_resume_attempts: 0,
            pending_history_record: None,
            pending_audio_track: None,
            pending_subtitle_track: None,
            pending_subtitle_off: None,
            last_video_rect: Rect::ZERO,
            video_surface: Arc::new(Mutex::new(crate::engine::VideoSurface::new())),
            active_popup_rects: Vec::new(),
            last_mouse_activity: std::time::Instant::now(),
            last_maximize_time: std::time::Instant::now() - std::time::Duration::from_secs(10),
            last_fullscreen_change: std::time::Instant::now() - std::time::Duration::from_secs(10),
            last_mouse_pos: None,
            is_top_hovered: false,
            is_bottom_hovered: false,
            pending_initial_file: None,
            global_hotkeys: crate::platform::GlobalHotkeyManager::new(),
            folder_scan_receiver: None,
            neighbor_scan_receiver: None,
            menu_opened_frame: 0,
            frame_counter: 0,
            last_viewport_size: None,
            seek_preview: crate::ui::SeekPreviewEngine::new(),
            drawer_tab: crate::ui::playlist_panel::DrawerTab::Playlist,
            drawer_browser_dir: dirs::video_dir().unwrap_or_else(|| PathBuf::from("C:\\")),
            drawer_browser_search: String::new(),
            drawer_sub_search: String::new(),
            intro_segment_key: None,
            intro_btn_shown_at: None,
            intro_last_time_pos: 0.0,
            last_skipped_chapter_index: None,
            has_initial_centered: false,
            pending_auto_fit_video: None,
            speed_hold_active: false,
            speed_hold_original: 1.0,
            space_press_start: None,
            ripple_seek: None,
            last_logged_dropped_frames: 0,
            last_heartbeat_log_time: std::time::Instant::now()
                .checked_sub(std::time::Duration::from_secs(10))
                .unwrap_or_else(std::time::Instant::now),
            debug_log_entries: std::collections::VecDeque::new(),
            show_debug_log_dialog: false,
            stats_for_nerds: crate::ui::StatsForNerdsDialog::new(),
            has_handled_eof: false,
            media_closed_this_frame: false,
            pending_delete_confirm: None,
            last_crop_policy: (String::new(), false, false),
            last_persisted_track_path: String::new(),
            last_persisted_audio_track: -1,
            last_persisted_subtitle_track: -1,
        };

        crate::ui::theme::VortexTheme::apply(&cc.egui_ctx, app.config.theme_mode);

        // Honour the saved "open on start" preferences.
        if app.config.show_control_panel {
            app.show_control_panel = true;
        }
        if app.config.show_playlist {
            app.show_playlist = true;
        }

        // Synchronize recent_files list and playback_history store on startup
        if app.config.recent_files.is_empty() && !app.playback_history.entries.is_empty() {
            app.config.recent_files = app.playback_history.entries.iter().map(|e| e.file_path.clone()).collect();
            let _ = app.config.save();
        } else if !app.config.recent_files.is_empty() && app.playback_history.entries.is_empty() {
            for f in &app.config.recent_files {
                let rt = app.config.get_resume_time(f).unwrap_or(0.0);
                app.playback_history.add_entry(f, rt, 0.0);
            }
        }

        if let Some(init_f) = initial_file {
            // Opened with specific file(s) (CLI / "Open With" / file association):
            // NEVER load previous playlist, start clean with only the opened files.
            app.pending_initial_file = Some(init_f);
            if !extra_initial_files.is_empty() {
                app.playlist.lock().unwrap().add_items(extra_initial_files);
            }
        } else if app.config.restore_last_playlist {
            // Direct launch without a file, and restore_last_playlist is enabled:
            // 1. Instant non-blocking batch restoration of previous playlist on startup
            let paths: Vec<std::path::PathBuf> = app.config.last_playlist.iter().map(std::path::PathBuf::from).collect();
            if !paths.is_empty() {
                let mut pl = app.playlist.lock().unwrap();
                pl.add_items(paths);
                let pl_clone = Arc::clone(&app.playlist);
                std::thread::spawn(move || {
                    // Snapshot unprobed paths under a brief lock so slow disk/SMB I/O
                    // never stalls the UI thread waiting on `playlist.lock()`.
                    let unprobed: Vec<(usize, std::path::PathBuf)> = {
                        let pl = pl_clone.lock().unwrap_or_else(|e| e.into_inner());
                        pl.items
                            .iter()
                            .enumerate()
                            .filter(|(_, it)| it.duration_secs.is_none() || it.duration_secs == Some(0.0))
                            .map(|(idx, it)| (idx, it.path.clone()))
                            .collect()
                    };
                    for (idx, path) in unprobed {
                        if let Some(dur) = crate::playlist::probe_media_duration(&path) {
                            let mut pl = pl_clone.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(item) = pl.items.get_mut(idx) {
                                if item.path == path {
                                    item.duration_secs = Some(dur);
                                }
                            } else if let Some(item) = pl.items.iter_mut().find(|it| it.path == path) {
                                item.duration_secs = Some(dur);
                            }
                        }
                    }
                });
            }

            // 2. Restore active playlist item index
            if let Some(idx) = app.config.last_playlist_index {
                let mut pl = app.playlist.lock().unwrap();
                if idx < pl.items.len() {
                    pl.current_index = Some(idx);
                }
            }

            // 3. Queue auto-resume of last played file if configured
            if app.config.auto_resume {
                if let Some(ref last_file) = app.config.last_played_file {
                    let last_path = std::path::PathBuf::from(last_file);
                    app.pending_initial_file = Some(last_path);
                }
            }
        } else if app.config.auto_resume {
            if let Some(ref last_file) = app.config.last_played_file {
                let last_path = std::path::PathBuf::from(last_file);
                app.pending_initial_file = Some(last_path);
            }
        }

        // Restore repeat mode and shuffle settings
        {
            let mut pl = app.playlist.lock().unwrap();
            let r_mode = match app.config.playlist_repeat_mode.as_str() {
                "RepeatAll" => crate::playlist::RepeatMode::RepeatAll,
                "RepeatTrack" => crate::playlist::RepeatMode::RepeatTrack,
                _ => crate::playlist::RepeatMode::Off,
            };
            pl.repeat_mode = r_mode;
            pl.set_shuffle(app.config.playlist_shuffle);
        }

        if let Ok(ref player) = app.player {
            let bg_ctx = cc.egui_ctx.clone();
            player.set_on_eof(move || {
                bg_ctx.request_repaint();
            });
        }

        crate::log_step("6c. VortexApp::new returning app");
        app
    }


    #[inline]
    pub fn playlist_lock(&self) -> std::sync::MutexGuard<'_, crate::playlist::Playlist> {
        self.playlist.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn restore_and_focus(&self, ctx: &egui::Context) {
        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            crate::platform::restore_window_from_tray(self.parent_hwnd);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    pub fn spawn_new_player_instance() {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg("--new-instance").spawn();
        }
    }

    fn record_external_media_file(&mut self, path: &std::path::Path, is_audio: bool) {
        let video_path = match &self.player {
            Ok(p) => p.stats().file_path,
            Err(_) => return,
        };
        if video_path.is_empty() {
            return;
        }
        let path_str = path.to_string_lossy().to_string();
        let mut pfc = self.config.get_per_file(&video_path).cloned().unwrap_or_default();
        let list = if is_audio {
            &mut pfc.external_audio_files
        } else {
            &mut pfc.external_subtitle_files
        };
        if !list.iter().any(|existing| existing.eq_ignore_ascii_case(&path_str)) {
            list.push(path_str);
            self.config.save_per_file(&video_path, pfc);
        }
    }

    fn load_subtitle_file_into_player(player: &Player, sub: &std::path::Path, secondary: bool) {
        let resolved_path = if sub.to_string_lossy().ends_with(".smi") {
            if let Ok(srt) = SamiParser::load_sami_file_as_srt(sub) {
                let fname = if secondary { "vortex_loaded_sec_smi.srt" } else { "vortex_loaded_smi.srt" };
                let temp_srt = std::env::temp_dir().join(fname);
                let _ = std::fs::write(&temp_srt, srt);
                temp_srt.to_string_lossy().to_string()
            } else {
                sub.to_string_lossy().to_string()
            }
        } else {
            sub.to_string_lossy().to_string()
        };
        if secondary {
            player.load_secondary_subtitle(&resolved_path);
        } else {
            player.load_external_subtitle(&resolved_path);
        }
    }

    fn save_playlist_via_dialog(&mut self) {
        if let Some(dest) = rfd::FileDialog::new()
            .add_filter("M3U8 Playlist", &["m3u8", "m3u"])
            .add_filter("Vortex / PotPlayer Playlist", &["dpl"])
            .set_file_name("playlist.m3u8")
            .save_file()
        {
            let res = {
                let pl = self.playlist.lock().unwrap();
                let is_dpl = dest
                    .extension()
                    .and_then(|e| e.to_str())
                    .map_or(false, |e| e.eq_ignore_ascii_case("dpl"));
                if is_dpl {
                    pl.save_dpl_file(&dest)
                } else {
                    pl.save_m3u_file(&dest)
                }
            };
            match res {
                Ok(()) => {
                    let name = dest.file_name().and_then(|n| n.to_str()).unwrap_or("playlist");
                    self.toast.success(format!("Saved playlist: {}", name));
                }
                Err(e) => {
                    self.toast.error_toast(format!("Playlist save failed: {}", e));
                }
            }
        }
    }

    fn handle_playlist_actions(
        &mut self,
        ctx: &egui::Context,
        pl_actions: crate::ui::playlist_panel::PlaylistActions,
        stats: &MediaStats,
        file_to_open: &mut Option<PathBuf>,
        is_detached_window: bool,
        detach_toggle: &mut bool,
        pin_toggle: &mut bool,
        close_detached: &mut bool,
    ) {
        if let Some(path) = pl_actions.play_path {
            *file_to_open = Some(path);
        }
        if let Some(path) = pl_actions.enqueue_path {
            self.playlist.lock().unwrap().add_item(path);
            self.osd.show("Added to Playlist".to_string(), 1200);
        }
        if let Some(path) = pl_actions.play_next_path {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("Track").to_string();
            self.playlist.lock().unwrap().play_next_queue.push_next(path);
            self.osd.show(format!("⏭ Play Next: {}", name), 1400);
        }
        if let Some(seek_t) = pl_actions.seek_to {
            if let Ok(ref player) = self.player {
                player.seek_absolute(seek_t);
            }
        }
        if pl_actions.add_bookmark {
            self.bookmark_mgr.add_bookmark(stats.time_pos, None);
            self.osd.show(format!("Bookmark Added: {}", format_time(stats.time_pos)), 1500);
        }
        if let Some(b_idx) = pl_actions.delete_bookmark_idx {
            if b_idx < self.bookmark_mgr.bookmarks.len() {
                self.bookmark_mgr.bookmarks.remove(b_idx);
            }
        }
        if pl_actions.add_files {
            if let Some(files) = rfd::FileDialog::new().pick_files() {
                let mut pl = self.playlist.lock().unwrap();
                pl.add_items(files);
                self.config.last_playlist = pl.items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
                self.config.last_playlist_index = pl.current_index;
                drop(pl);
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
            }
        }
        if pl_actions.add_folder {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                self.open_folder(folder);
            }
        }
        if pl_actions.save_playlist {
            self.save_playlist_via_dialog();
        }
        if pl_actions.order_changed {
            let pl = self.playlist.lock().unwrap();
            self.config.last_playlist = pl.items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
            self.config.last_playlist_index = pl.current_index;
            drop(pl);
            let _ = self.config.save();
        }
        if pl_actions.clear_playlist {
            self.playlist.lock().unwrap().clear();
            self.config.last_playlist.clear();
            self.config.last_playlist_index = None;
            let _ = self.config.save();
        }
        if pl_actions.add_url {
            self.show_stream_url_dialog = true;
        }
        if pl_actions.cycle_repeat {
            let mode = self.playlist.lock().unwrap().repeat_mode;
            self.config.playlist_repeat_mode = match mode {
                crate::playlist::RepeatMode::RepeatAll => "RepeatAll".to_string(),
                crate::playlist::RepeatMode::RepeatTrack => "RepeatTrack".to_string(),
                _ => "Off".to_string(),
            };
            let _ = self.config.save();
            let msg = match mode {
                crate::playlist::RepeatMode::RepeatAll => "Repeat: All Tracks",
                crate::playlist::RepeatMode::RepeatTrack => "Repeat: Current Track",
                crate::playlist::RepeatMode::Off => "Repeat: Off",
            };
            self.osd.show(msg.to_string(), 1500);
        }
        if pl_actions.toggle_shuffle {
            let is_shuf = self.playlist.lock().unwrap().is_shuffle();
            self.config.playlist_shuffle = is_shuf;
            let _ = self.config.save();
            let msg = if is_shuf { "Shuffle: ON" } else { "Shuffle: OFF" };
            self.osd.show(msg.to_string(), 1500);
        }
        if pl_actions.toggle_restore_prev {
            self.config.restore_last_playlist = !self.config.restore_last_playlist;
            let _ = self.config.save();
            let msg = if self.config.restore_last_playlist {
                "Restore Prev Playlist: Enabled"
            } else {
                "Restore Prev Playlist: Disabled"
            };
            self.osd.show(msg.to_string(), 1500);
        }
        if pl_actions.toggle_detach {
            if is_detached_window {
                *detach_toggle = true;
            } else {
                self.config.playlist_detached = true;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                self.toast.info("Playlist: Detached (Floating Window)");
            }
        }
        if pl_actions.toggle_pin && is_detached_window {
            *pin_toggle = true;
        }
        if pl_actions.close_playlist {
            if is_detached_window {
                *close_detached = true;
            } else {
                self.toggle_playlist_unified(ctx);
            }
        }
    }

    pub fn trigger_ripple_seek(&mut self, is_forward: bool, step: f64) {
        if let Some(ref mut rip) = self.ripple_seek {
            if rip.is_forward == is_forward && rip.start_time.elapsed().as_secs_f32() < 0.75 {
                rip.accumulated_seconds += step;
                rip.start_time = std::time::Instant::now();
                return;
            }
        }
        self.ripple_seek = Some(RippleSeekState {
            is_forward,
            start_time: std::time::Instant::now(),
            accumulated_seconds: step,
        });
    }

    pub fn save_current_playback_state(&mut self) {
        self.config.last_playlist = self.playlist.lock().unwrap().items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
        self.config.last_playlist_index = self.playlist.lock().unwrap().current_index;
        self.config.playlist_repeat_mode = match self.playlist.lock().unwrap().repeat_mode {
            crate::playlist::RepeatMode::RepeatAll => "RepeatAll".to_string(),
            crate::playlist::RepeatMode::RepeatTrack => "RepeatTrack".to_string(),
            _ => "Off".to_string(),
        };
        self.config.playlist_shuffle = self.playlist.lock().unwrap().is_shuffle();
        if let Ok(ref player) = self.player {
            let stats = player.stats();
            if !stats.file_path.is_empty() {
                let pending_for_this_file = self.pending_resume.as_ref().and_then(|(p, pos)| {
                    if crate::engine::player::canonical_media_key(p) == crate::engine::player::canonical_media_key(&stats.file_path)
                        && stats.time_pos < *pos - 2.0
                    {
                        Some(*pos)
                    } else {
                        None
                    }
                });
                let save_pos = if let Some(pending_pos) = pending_for_this_file {
                    pending_pos
                } else if stats.duration > 0.0 && stats.time_pos >= stats.duration - 8.0 {
                    0.0
                } else if stats.time_pos > 1.0 {
                    stats.time_pos
                } else {
                    0.0
                };
                self.config.save_resume_time(&stats.file_path, save_pos);
                self.playback_history.update_position(&stats.file_path, stats.time_pos, stats.duration);
                self.config.last_played_file = Some(stats.file_path.clone());

                let existing_pfc = self.config.get_per_file(&stats.file_path).cloned().unwrap_or_default();
                let pfc = crate::config::PerFileConfig {
                    audio_track_id: if stats.selected_audio_track > 0 { Some(stats.selected_audio_track) } else { None },
                    subtitle_track_id: if stats.selected_subtitle_track > 0 { Some(stats.selected_subtitle_track) } else { None },
                    subtitles_disabled: Some(stats.selected_subtitle_track == 0),
                    audio_delay: Some(stats.audio_delay),
                    subtitle_delay: Some(stats.subtitle_delay),
                    aspect_ratio: Some(stats.aspect_ratio.clone()),
                    resume_pos: Some(save_pos),
                    external_audio_files: existing_pfc.external_audio_files,
                    external_subtitle_files: existing_pfc.external_subtitle_files,
                };
                self.config.save_per_file(&stats.file_path, pfc);
            }
        }
        let (config_clone, config_rev) = self.config.snapshot();
        std::thread::spawn(move || {
            let _ = config_clone.save_snapshot(config_rev);
        });
    }

    /// Persist the audio/subtitle track selection for the current file as soon
    /// as it changes, so the choice survives even if the app is killed before
    /// a clean shutdown (e.g. a crash or a hard kill).
    pub fn persist_track_selection_if_changed(&mut self, stats: &MediaStats) {
        let path = stats.file_path.clone();
        if path.is_empty() {
            return;
        }
        if self.last_persisted_track_path != path {
            self.last_persisted_track_path = path.clone();
            self.last_persisted_audio_track = stats.selected_audio_track;
            self.last_persisted_subtitle_track = stats.selected_subtitle_track;
            return;
        }
        let mut changed = false;
        if self.last_persisted_audio_track != stats.selected_audio_track {
            self.last_persisted_audio_track = stats.selected_audio_track;
            changed = true;
        }
        if self.last_persisted_subtitle_track != stats.selected_subtitle_track {
            self.last_persisted_subtitle_track = stats.selected_subtitle_track;
            changed = true;
        }
        if changed {
            let mut pfc = self.config.get_per_file(&path).cloned().unwrap_or_default();
            pfc.audio_track_id = if stats.selected_audio_track > 0 { Some(stats.selected_audio_track) } else { None };
            pfc.subtitle_track_id = if stats.selected_subtitle_track > 0 { Some(stats.selected_subtitle_track) } else { None };
            pfc.subtitles_disabled = Some(stats.selected_subtitle_track == 0);
            self.config.save_per_file(&path, pfc);
            let (cfg, cfg_rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = cfg.save_snapshot(cfg_rev);
            });
        }
    }

    pub fn open_media_file(&mut self, path: PathBuf) {
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let low = ext.to_ascii_lowercase();
            if low == "m3u" || low == "m3u8" || low == "dpl" {
                let load_res = {
                    let mut pl = self.playlist.lock().unwrap();
                    if low == "dpl" {
                        pl.load_dpl_file(&path)
                    } else {
                        pl.load_m3u_file(&path)
                    }
                };
                match load_res {
                    Ok(()) => {
                        let first = self.playlist.lock().unwrap().items.first().map(|it| it.path.clone());
                        if let Some(first_path) = first {
                            self.show_playlist = true;
                            self.open_media_file(first_path);
                        } else {
                            self.toast.info("Playlist file had no entries");
                        }
                    }
                    Err(e) => self.toast.error_toast(format!("Failed to load playlist: {}", e)),
                }
                return;
            }
        }

        // Deeply nested Windows paths (> MAX_PATH) must use the extended-length
        // prefix everywhere: libmpv refuses them otherwise, and stats.file_path
        // / resume / auto-fit comparisons would no longer match the path we
        // stored.
        let path = crate::engine::player::normalize_media_path_buf(path);
        if let Some(ref last_p) = self.last_opened_path {
            if last_p == &path && self.last_opened_time.elapsed().as_millis() < 200 {
                return;
            }
        }
        self.last_opened_path = Some(path.clone());
        self.last_opened_time = std::time::Instant::now();
        self.is_loading_media = true;
        self.media_load_start = std::time::Instant::now();
        self.prev_was_playing = false;

        crate::log_step(&format!("20. open_media_file entered for {:?}", path));
        self.save_current_playback_state();
        crate::log_step("21. save_current_playback_state done");

        self.last_logged_dropped_frames = 0;
        let open_log = format!("[MEDIA OPENED] Loading \"{}\"", path.display());
        crate::log_playback_debug(&open_log);
        if self.debug_log_entries.len() >= 500 {
            self.debug_log_entries.pop_front();
        }
        self.debug_log_entries.push_back(open_log);
        if let Ok(ref player) = self.player {
            let path_str = path.to_string_lossy().to_string();
            
            let is_audio = if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                matches!(
                    ext.to_lowercase().as_str(),
                    "flac" | "mp3" | "wav" | "m4a" | "aac" | "ogg" | "opus" | "wma" | "alac" | "aiff" | "ape" | "ac3" | "dts"
                )
            } else {
                false
            };

            // Audio songs always start from 0:00 (videos only auto-resume if > 5.0s)
            let resume_pos = if self.config.auto_resume && !is_audio {
                self.config.get_resume_time(&path_str).filter(|&t| t > 5.0)
            } else {
                None
            };


            if let Some(pos) = resume_pos {
                self.pending_resume = Some((path_str.clone(), pos));
                self.pending_resume_seek_at = None;
                self.pending_resume_attempts = 0;
                let msg = format!("Resumed at {}", format_time(pos));
                self.osd.show(msg, 2000);
            } else {
                self.pending_resume = None;
                self.pending_resume_seek_at = None;
                self.pending_resume_attempts = 0;
                let filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                self.osd.show(format!("Playing: {}", filename), 2000);
            }
            self.last_saved_time_pos = resume_pos.unwrap_or(0.0);

            let idx = self.playlist.lock().unwrap().add_item(path.clone());
            self.playlist.lock().unwrap().current_index = Some(idx);
            self.prev_was_playing = false;
            self.config.last_playlist = self.playlist.lock().unwrap().items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
            self.config.last_playlist_index = Some(idx);
            // Do not touch last_played_file / recent_files / history yet: only a
            // file that actually starts playing belongs there. A failed load is
            // reported via `report_load_failure`, which drops this record.
            self.pending_history_record = Some((path_str.clone(), resume_pos.unwrap_or(0.0)));
            self.pending_auto_fit_video = Some(path_str.clone());

            // Restore last used soundtrack (audio track) and subtitle track for this file
            let pfc = self.config.get_per_file(&path_str).cloned();
            if let Some(ref p) = pfc {
                self.pending_audio_track = p.audio_track_id.map(|id| (path_str.clone(), id));
                self.pending_subtitle_track = p.subtitle_track_id.map(|id| (path_str.clone(), id));
                // The subtitles were switched off for this file: re-apply that
                // instead of letting mpv pick a track again.
                self.pending_subtitle_off = if p.subtitles_disabled == Some(true) {
                    Some(path_str.clone())
                } else {
                    None
                };
            } else {
                self.pending_audio_track = None;
                self.pending_subtitle_track = None;
                self.pending_subtitle_off = None;
            }
            self.last_priority_track_path.clear();

            if let Ok(mut surface) = self.video_surface.lock() {
                surface.has_rendered_any_frame = false;
            }
            self.seek_preview.retain_file(&path);

            // Asynchronously dispatch blocking mpv file loading to a background worker
            // so the main UI thread never hitches, freezes or stutters
            let player_clone = Arc::clone(player);
            let path_str_clone = path_str.clone();
            let config_clone = self.config.clone();
            let resume_pos_val = resume_pos;
            let is_audio_val = is_audio;
            let pfc_clone = pfc;
            let current_gen = self.load_generation.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            let load_gen_clone = Arc::clone(&self.load_generation);

            std::thread::spawn(move || {
                if load_gen_clone.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                    return;
                }
                if is_audio_val {
                    player_clone.set_property_string("vid", "no");
                    player_clone.set_property_string("audio-display", "no");
                    player_clone.set_property_string("video", "no");
                } else {
                    player_clone.set_property_string("vid", "auto");
                    player_clone.set_property_string("audio-display", "no");
                    player_clone.set_property_string("video", "auto");
                    player_clone.set_property_string("vo", "libmpv");
                }

                player_clone.set_property_string("alang", &config_clone.audio_languages);
                player_clone.set_property_string("slang", &config_clone.subtitle_languages);

                if load_gen_clone.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                    return;
                }

                if let Some(pos) = resume_pos_val {
                    player_clone.load_file_with_start(&path_str_clone, Some(pos));
                } else {
                    player_clone.load_file(&path_str_clone);
                }

                if load_gen_clone.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                    return;
                }

                player_clone.play();

                // Apply per-file delay overrides if previously saved for this media file
                if let Some(ref p) = pfc_clone {
                    if let Some(adelay) = p.audio_delay {
                        player_clone.set_property_string("audio-delay", &adelay.to_string());
                    }
                    if let Some(sdelay) = p.subtitle_delay {
                        player_clone.set_property_string("sub-delay", &sdelay.to_string());
                    }
                }
            });

            let (cfg_save, cfg_save_rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = cfg_save.save_snapshot(cfg_save_rev);
            });

            if self.config.auto_load_next_episode && self.playlist.lock().unwrap().len() <= 1 {
                let scan_path = path.clone();
                let (tx, rx) = std::sync::mpsc::channel();
                self.neighbor_scan_receiver = Some(rx);
                std::thread::spawn(move || {
                    let folder_files = scanner::scan_neighboring_episodes(&scan_path);
                    let _ = tx.send(folder_files);
                });
            }

            self.bookmark_mgr.set_video(Some(&path));

            // Auto-discover and parse matching subtitle sidecars for Dialogue Search Explorer
            if let Some((sub_path, lines)) = crate::subtitles::find_and_load_matching_subtitles(&path) {
                self.subtitle_explorer.lines = lines;
                self.subtitle_explorer.loaded_source = sub_path.file_name().unwrap_or_default().to_string_lossy().to_string();
            } else {
                self.subtitle_explorer.lines.clear();
                self.subtitle_explorer.loaded_source.clear();
            }

            // Load SAMI (.smi) external subtitles and any previously saved external audio/subtitle files
            let path_clone = path.clone();
            let player_clone = Arc::clone(player);
            let ext_load_gen = Arc::clone(&self.load_generation);
            let saved_pfc = self.config.get_per_file(&path_str).cloned().unwrap_or_default();
            let saved_ext_audio = saved_pfc.external_audio_files;
            let saved_ext_subs = saved_pfc.external_subtitle_files;
            std::thread::spawn(move || {
                if ext_load_gen.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                    return;
                }
                let subs = scanner::find_associated_subtitles(&path_clone);
                for (smi_idx, s) in subs.into_iter().enumerate() {
                    if ext_load_gen.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                        return;
                    }
                    if s.to_string_lossy().to_lowercase().ends_with(".smi") {
                        if let Ok(srt) = SamiParser::load_sami_file_as_srt(&s) {
                            let temp_srt = std::env::temp_dir().join(format!(
                                "vortex_auto_smi_{}_{}_{}.srt",
                                std::process::id(),
                                current_gen,
                                smi_idx
                            ));
                            if std::fs::write(&temp_srt, srt).is_ok() {
                                player_clone.load_external_subtitle(&temp_srt.to_string_lossy());
                            }
                        }
                    }
                }
                for aud in saved_ext_audio {
                    if ext_load_gen.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                        return;
                    }
                    if std::path::Path::new(&aud).exists() {
                        player_clone.load_external_audio(&aud);
                    }
                }
                for sub in saved_ext_subs {
                    if ext_load_gen.load(std::sync::atomic::Ordering::SeqCst) != current_gen {
                        return;
                    }
                    let sub_path = std::path::Path::new(&sub);
                    if sub_path.exists() {
                        Self::load_subtitle_file_into_player(&player_clone, sub_path, false);
                    }
                }
            });

            self.last_logged_dropped_frames = 0;
            self.last_heartbeat_log_time = std::time::Instant::now();
            let start_msg = format!("Started playback: {}", path_str);
            crate::log_playback_debug(&start_msg);
            let time_str = chrono::Local::now().format("%H:%M:%S%.3f").to_string();
            self.debug_log_entries.push_back(format!("[{}] {}", time_str, start_msg));
            if self.debug_log_entries.len() > 600 {
                self.debug_log_entries.pop_front();
            }
        }
    }

    pub fn open_folder(&mut self, folder: PathBuf) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.folder_scan_receiver = Some(rx);
        self.osd.show("Scanning folder...".to_string(), 1500);

        std::thread::spawn(move || {
            let media_files = scanner::scan_folder_recursive(&folder);
            let _ = tx.send(media_files);
        });
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context, stats: &mut MediaStats) {
        let mut open_file_path: Option<PathBuf> = None;
        let mut open_folder_path: Option<PathBuf> = None;
        let mut toggle_fullscreen_requested = false;
        let mut exit_fullscreen_requested = false;
        let mut toggle_pip_requested = false;
        let mut window_resize_preset: Option<f32> = None;
        let mut center_window_requested = false;
        let mut snap_aspect_ratio_requested = false;
        let mut do_skip_intro_key = false;
        let mut toggle_word_hud_key = false;
        let mut toggle_playlist_unified_requested = false;
        let mut do_close_file = false;
        let mut ripple_seek_trigger: Option<(bool, f64)> = None;

        let wants_kb = ctx.egui_wants_keyboard_input();

        // ── Sleep Timer Expiration Check ─────────────────────────────────────
        if self.sleep_timer.is_expired() {
            let action = self.sleep_timer.completion_action;
            self.sleep_timer.cancel();
            if let Ok(ref player) = self.player {
                player.pause();
            }
            self.osd.show(format!("🌙 Sleep Timer Triggered: {}", action.label()), 3000);
            if action == crate::engine::PlaybackCompletionAction::ExitPlayer {
                self.allow_close_to_exit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.sleep_timer.execute_system_action();
            }
        }

        if let Ok(ref player) = self.player {
            let is_capturing_shortcut = self.shortcuts_dialog.editor.capturing_action_id.is_some()
                || (self.show_preferences && self.preferences_dialog.shortcut_editor.capturing_action_id.is_some());
            if is_capturing_shortcut {
                return;
            }
            let input = ctx.input(|i| i.clone());

            // ── Escape: Close Dialogs / Popups / Exit Fullscreen ───────────────
            if input.key_pressed(egui::Key::Escape) {
                let had_dialog = self.has_open_dialog()
                    || self.subtitle_lookup.hud_open
                    || self.show_main_menu
                    || self.show_speed_popup
                    || self.show_audio_channels_popup;

                self.show_main_menu = false;
                self.show_preferences = false;
                self.show_control_panel = false;
                self.show_bookmark_overlay = false;
                self.show_mediainfo_dialog = false;
                self.show_capture_dialog = false;
                self.show_stream_url_dialog = false;
                self.show_about_dialog = false;
                self.show_peq_dialog = false;
                self.show_sleep_timer_dialog = false;
                self.show_update_dialog = false;
                self.show_surround_eq_dialog = false;
                self.show_jump_time_dialog = false;
                self.show_library_view = false;
                self.show_speed_popup = false;
                self.show_audio_channels_popup = false;
                self.bookmark_studio.is_open = false;
                self.subtitle_explorer.is_open = false;
                self.file_navigator.is_open = false;
                self.network_browser.is_open = false;
                self.gif_maker.is_open = false;
                self.device_capture.is_open = false;
                if self.subtitle_lookup.hud_open {
                    self.subtitle_lookup.close_hud();
                }
                self.subtitle_lookup.is_open = false;
                self.record_dialog.is_open = false;
                self.contact_sheet_dialog.is_open = false;
                self.broadcast_dialog.is_open = false;
                self.boss_key_dialog.is_open = false;
                self.stereo_3d_dialog.is_open = false;
                self.karaoke_studio.is_open = false;
                self.subtitle_studio.is_open = false;
                self.screen_capture.is_open = false;
                self.iptv_guide.is_open = false;
                self.logo_watermark.is_open = false;
                self.disc_nav.is_open = false;
                self.web_remote.is_open = false;
                self.zoom_magnifier.is_open = false;
                self.radio_directory.is_open = false;
                self.damaged_file_repair.is_open = false;
                self.auto_skip_dialog.is_open = false;
                self.subtitle_convert_dialog.is_open = false;
                self.ai_dub_dialog.is_open = false;
                self.deinterlace_dialog.is_open = false;
                self.ab_repeat_dialog.is_open = false;
                self.motion_interpolation.is_open = false;
                self.color_lut_dialog.is_open = false;
                self.ai_audio.is_open = false;
                self.loudness_radar.is_open = false;
                self.cinema_matte.is_open = false;
                self.motion_vector_inspector.is_open = false;
                self.pitch_formant.is_open = false;
                self.chapter_marker_dialog.is_open = false;
                self.audio_compressor.is_open = false;
                self.video_crop.is_open = false;
                self.goto_frame.is_open = false;
                self.video_wall_matrix.is_open = false;
                self.binaural_crossfeed.is_open = false;
                self.shader_studio.is_open = false;
                self.playback_history.is_open = false;
                self.pending_delete_confirm = None;
                self.show_debug_log_dialog = false;
                self.shortcuts_dialog.is_open = false;
                if !self.stats_for_nerds.is_pinned {
                    self.stats_for_nerds.is_open = false;
                }

                if self.is_fullscreen && !had_dialog {
                    exit_fullscreen_requested = true;
                }
            }

            // ── Function Keys & Telemetry HUD ─────────────────────────────────
            if !wants_kb && input.key_pressed(egui::Key::F1) && !input.modifiers.ctrl {
                self.show_about_dialog = !self.show_about_dialog;
            }
            if !wants_kb && (crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "shortcuts_help")
                || (input.modifiers.shift && input.key_pressed(egui::Key::Slash) && !input.modifiers.ctrl && !input.modifiers.alt))
            {
                self.shortcuts_dialog.is_open = !self.shortcuts_dialog.is_open;
            }
            if !wants_kb && input.modifiers.ctrl && input.key_pressed(egui::Key::F1) {
                self.show_mediainfo_dialog = !self.show_mediainfo_dialog;
                if self.show_mediainfo_dialog {
                    self.osd.show_media_info = false;
                    if input.modifiers.shift {
                        self.mediainfo_dialog.selected_tab = 1;
                    }
                }
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_preferences") {
                self.show_preferences = !self.show_preferences;
            }
            if !wants_kb && (crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_control_panel") || input.key_pressed(egui::Key::F7)) {
                self.show_control_panel = !self.show_control_panel;
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_playlist") {
                toggle_playlist_unified_requested = true;
            }
            if !wants_kb && input.key_pressed(egui::Key::F9) {
                self.show_peq_dialog = !self.show_peq_dialog;
            }
            let is_fullscreen_key = !wants_kb && (
                crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_fullscreen")
                    || (input.key_pressed(egui::Key::Enter) && !input.modifiers.ctrl && !input.modifiers.alt && !input.modifiers.command && !input.modifiers.shift)
                    || (input.key_pressed(egui::Key::F) && !input.modifiers.ctrl && !input.modifiers.alt && !input.modifiers.command && !input.modifiers.shift)
            );
            if is_fullscreen_key {
                toggle_fullscreen_requested = true;
            }
            if !wants_kb && (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::Enter) {
                if let Ok(ref player) = self.player {
                    let next_ar = player.cycle_aspect_ratio();
                    self.osd.show(format!("Aspect Ratio: {}", next_ar.to_uppercase()), 1200);
                }
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_library") {
                self.show_library_view = !self.show_library_view;
            }
            if !wants_kb && input.key_pressed(egui::Key::Tab) && !self.show_mediainfo_dialog {
                self.osd.toggle_media_info();
            }

            // ── File & Stream Open Dialogs ────────────────────────────────────
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "open_file") {
                if let Some(file) = rfd::FileDialog::new()
                    .add_filter("Media & Playlists", &["mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "mp3", "flac", "wav", "dpl", "m3u", "m3u8"])
                    .pick_file()
                {
                    open_file_path = Some(file);
                }
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "sub_lookup") {
                self.subtitle_lookup.toggle();
                if self.subtitle_lookup.is_open {
                    self.subtitle_lookup.set_default_query_if_empty(&stats.file_path);
                }
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "open_folder") {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    open_folder_path = Some(folder);
                }
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "open_url") {
                self.show_stream_url_dialog = !self.show_stream_url_dialog;
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.modifiers.shift && input.key_pressed(egui::Key::U) {
                self.show_update_dialog = true;
                self.update_dialog.check_for_updates();
            }

            // ── Ctrl / Cmd Combinations ───────────────────────────────────────
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::P) && !input.modifiers.shift && !input.modifiers.alt {
                toggle_playlist_unified_requested = true;
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "stats_for_nerds") {
                self.stats_for_nerds.toggle();
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.modifiers.shift && input.key_pressed(egui::Key::D) {
                self.show_debug_log_dialog = !self.show_debug_log_dialog;
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.modifiers.shift && input.key_pressed(egui::Key::N) {
                self.stats_for_nerds.toggle();
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::R) && !input.modifiers.shift && !input.modifiers.alt {
                let mode = self.playlist.lock().unwrap().cycle_repeat_mode();
                let msg = match mode {
                    crate::playlist::RepeatMode::RepeatAll => "Repeat: All Tracks",
                    crate::playlist::RepeatMode::RepeatTrack => "Repeat: Current Track",
                    crate::playlist::RepeatMode::Off => "Repeat: Off",
                };
                self.osd.show(msg.to_string(), 1500);
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::S) && !input.modifiers.shift && !input.modifiers.alt {
                self.show_capture_dialog = !self.show_capture_dialog;
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "take_screenshot") {
                if let Some(pic_dir) = dirs::picture_dir() {
                    let path = pic_dir.join(format!("VortexPlayer_{}.jpg", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
                    player.take_screenshot(&path);
                    self.toast.success("Screenshot saved to Pictures");
                }
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::G) && !input.modifiers.shift && !input.modifiers.alt {
                self.gif_maker.is_open = !self.gif_maker.is_open;
            }
            if input.modifiers.alt && input.key_pressed(egui::Key::F4) {
                self.allow_close_to_exit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            let is_close_file_key = !wants_kb
                && (crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "close_file")
                    || (input.key_pressed(egui::Key::F4) && !input.modifiers.alt));
            if is_close_file_key && !self.show_main_menu {
                do_close_file = true;
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::B) && !input.modifiers.shift && !input.modifiers.alt {
                self.broadcast_dialog.is_open = !self.broadcast_dialog.is_open;
            }
            if !wants_kb && crate::ui::shortcuts_dialog::is_action_pressed(&input, &self.config, "toggle_subtitles") {
                player.toggle_subtitles();
                self.osd.show("Toggle Subtitles".to_string(), 1200);
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::I) && !input.modifiers.shift && !input.modifiers.alt {
                self.iptv_guide.is_open = !self.iptv_guide.is_open;
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::D) && !input.modifiers.shift && !input.modifiers.alt {
                self.disc_nav.is_open = !self.disc_nav.is_open;
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::F6) && !input.modifiers.shift && !input.modifiers.alt {
                let next_ar = player.cycle_aspect_ratio();
                self.osd.show(format!("Aspect Ratio: {}", next_ar.to_uppercase()), 1200);
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::OpenBracket) && !input.modifiers.shift && !input.modifiers.alt {
                let time_str = self.bookmark_mgr.set_loop_a(stats.time_pos);
                self.osd.show(format!("[A-B Repeat] Set A: {}", time_str), 1500);
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::CloseBracket) && !input.modifiers.shift && !input.modifiers.alt {
                match self.bookmark_mgr.set_loop_b(stats.time_pos) {
                    Ok(time_str) => self.osd.show(format!("[A-B Repeat] Set B: {}", time_str), 1500),
                    Err(e) => self.osd.show(format!("[A-B Repeat] Error: {}", e), 1500),
                }
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::Backslash) && !input.modifiers.shift && !input.modifiers.alt {
                self.bookmark_mgr.clear_ab_loop();
                self.osd.show("[A-B Repeat] Cleared".to_string(), 1200);
            }
            if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::L) && !input.modifiers.shift && !input.modifiers.alt {
                if self.bookmark_mgr.ab_loop.point_a.is_none() {
                    let time_str = self.bookmark_mgr.set_loop_a(stats.time_pos);
                    self.osd.show(format!("[A-B Loop] Set Point A: {}", time_str), 1500);
                } else if self.bookmark_mgr.ab_loop.point_b.is_none() {
                    match self.bookmark_mgr.set_loop_b(stats.time_pos) {
                        Ok(time_str) => self.osd.show(format!("[A-B Loop] Set Point B: {}", time_str), 1500),
                        Err(e) => self.osd.show(format!("[A-B Loop] Error: {}", e), 1500),
                    }
                } else {
                    self.bookmark_mgr.clear_ab_loop();
                    self.osd.show("[A-B Loop] Cleared".to_string(), 1200);
                }
            }

            // ── Ctrl+Shift Combinations ───────────────────────────────────────
            if !wants_kb && input.modifiers.ctrl && input.modifiers.shift && !input.modifiers.alt {
                if input.key_pressed(egui::Key::Z) {
                    self.show_sleep_timer_dialog = !self.show_sleep_timer_dialog;
                }
                if input.key_pressed(egui::Key::V) {
                    self.visualizer.toggle();
                    let state = if self.visualizer.is_visible { "ON" } else { "OFF" };
                    self.osd.show(format!("Visualizer Suite: {}", state), 1200);
                }
                if input.key_pressed(egui::Key::Num7) {
                    self.show_surround_eq_dialog = !self.show_surround_eq_dialog;
                }
                if input.key_pressed(egui::Key::B) {
                    self.bookmark_studio.is_open = !self.bookmark_studio.is_open;
                }
                if input.key_pressed(egui::Key::S) {
                    self.subtitle_explorer.is_open = !self.subtitle_explorer.is_open;
                }
                if input.key_pressed(egui::Key::L) {
                    self.lyrics_overlay.toggle_enabled();
                    let state = if self.lyrics_overlay.is_enabled { "ON" } else { "OFF" };
                    self.osd.show(format!("Lyrics Overlay: {}", state), 1500);
                }
                if input.key_pressed(egui::Key::E) {
                    if let Some(ref path) = self.bookmark_mgr.current_video_path {
                        match crate::bookmark::PbfFile::save_for_video(path, &self.bookmark_mgr.bookmarks) {
                            Ok(pbf_path) => {
                                let msg = format!("Exported PBF: {}", pbf_path.file_name().unwrap_or_default().to_string_lossy());
                                self.toast.success(msg);
                            }
                            Err(e) => {
                                self.toast.error_toast(format!("PBF Export failed: {}", e));
                            }
                        }
                    }
                }
                if input.key_pressed(egui::Key::R) {
                    self.ab_repeat_dialog.is_open = !self.ab_repeat_dialog.is_open;
                }
                if input.key_pressed(egui::Key::A) {
                    self.auto_skip_dialog.is_open = !self.auto_skip_dialog.is_open;
                }
                if input.key_pressed(egui::Key::T) {
                    self.color_lut_dialog.is_open = !self.color_lut_dialog.is_open;
                }
                if input.key_pressed(egui::Key::M) {
                    self.motion_interpolation.is_open = !self.motion_interpolation.is_open;
                }
                if input.key_pressed(egui::Key::N) {
                    self.audio_compressor.is_open = !self.audio_compressor.is_open;
                }
                if input.key_pressed(egui::Key::C) {
                    self.video_crop.is_open = !self.video_crop.is_open;
                }
                if input.key_pressed(egui::Key::G) {
                    self.goto_frame.is_open = !self.goto_frame.is_open;
                }
                if input.key_pressed(egui::Key::I) {
                    self.deinterlace_dialog.is_open = !self.deinterlace_dialog.is_open;
                }
                if input.key_pressed(egui::Key::Delete) {
                    let path_opt = {
                        let pl = self.playlist_lock();
                        pl.current_index.and_then(|idx| pl.items.get(idx).map(|it| it.path.clone()))
                    };
                    if let Some(path) = path_opt {
                        self.pending_delete_confirm = Some(path);
                    }
                }
            }

            // ── Alt Combinations ──────────────────────────────────────────────
            if !wants_kb && input.modifiers.alt && !input.modifiers.ctrl && !input.modifiers.shift {
                if input.key_pressed(egui::Key::Enter) {
                    toggle_fullscreen_requested = true;
                }
                if input.key_pressed(egui::Key::Num1) {
                    window_resize_preset = Some(0.5);
                }
                if input.key_pressed(egui::Key::Num2) {
                    window_resize_preset = Some(1.0);
                }
                if input.key_pressed(egui::Key::Num3) {
                    window_resize_preset = Some(1.5);
                }
                if input.key_pressed(egui::Key::Num4) {
                    window_resize_preset = Some(2.0);
                }
                if input.key_pressed(egui::Key::Num5) || input.key_pressed(egui::Key::Num0) {
                    snap_aspect_ratio_requested = true;
                }
                if input.key_pressed(egui::Key::C) {
                    if let Ok(ref p) = self.player {
                        let is_crop = p.toggle_crop_fill();
                        self.config.aspect_ratio = if is_crop { "crop_fill".to_string() } else { "auto".to_string() };
                    let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                        let msg = if is_crop { "Crop to Fill: ON (Zero Black Bars)" } else { "Aspect Ratio: Auto (Fit to Screen)" };
                        self.osd.show(msg.to_string(), 1500);
                    }
                }
                if input.key_pressed(egui::Key::PageUp) {
                    self.config.subtitle_font_size = (self.config.subtitle_font_size + 2.0).clamp(10.0, 80.0);
                    player.set_subtitle_font_size(self.config.subtitle_font_size);
                    self.osd.show(format!("Subtitle Size: {:.0}pt", self.config.subtitle_font_size), 1200);
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                }
                if input.key_pressed(egui::Key::PageDown) {
                    self.config.subtitle_font_size = (self.config.subtitle_font_size - 2.0).clamp(10.0, 80.0);
                    player.set_subtitle_font_size(self.config.subtitle_font_size);
                    self.osd.show(format!("Subtitle Size: {:.0}pt", self.config.subtitle_font_size), 1200);
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                }
                if input.key_pressed(egui::Key::L) {
                    self.lyrics_overlay.toggle_expanded();
                    let state = if self.lyrics_overlay.is_expanded { "Expanded" } else { "Mini" };
                    self.osd.show(format!("Lyrics Studio: {}", state), 1500);
                }
                if input.key_pressed(egui::Key::ArrowUp) {
                    self.config.subtitle_vertical_pos = (self.config.subtitle_vertical_pos - 2.0).clamp(0.0, 115.0);
                    player.set_subtitle_pos(self.config.subtitle_vertical_pos);
                    self.osd.show(format!("Subtitle Position: {:.0}%", self.config.subtitle_vertical_pos), 1200);
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                }
                if input.key_pressed(egui::Key::ArrowDown) {
                    self.config.subtitle_vertical_pos = (self.config.subtitle_vertical_pos + 2.0).clamp(0.0, 115.0);
                    player.set_subtitle_pos(self.config.subtitle_vertical_pos);
                    self.osd.show(format!("Subtitle Position: {:.0}%", self.config.subtitle_vertical_pos), 1200);
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                }
                if input.key_pressed(egui::Key::Home) {
                    self.config.subtitle_font_size = 28.0;
                    self.config.subtitle_vertical_pos = 102.0;
                    player.set_subtitle_font_size(28.0);
                    player.set_subtitle_pos(102.0);
                    self.osd.show("Subtitle Size & Position: Reset".to_string(), 1200);
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                }
                if input.key_pressed(egui::Key::R) {
                    self.record_dialog.is_open = !self.record_dialog.is_open;
                }
                if input.key_pressed(egui::Key::H) {
                    self.config.video_flip_horizontal = !self.config.video_flip_horizontal;
                    let mut fx = crate::engine::VideoEffectsConfig::default();
                    fx.flip_horizontal = self.config.video_flip_horizontal;
                    fx.flip_vertical = self.config.video_flip_vertical;
                    fx.deband = self.config.video_deband;
                    fx.lut_file = self.config.lut_file.clone();
                    player.set_video_filter(&fx.build_video_filter_string());
                    let state = if self.config.video_flip_horizontal { "ON" } else { "OFF" };
                    self.osd.show(format!("Horizontal Flip: {}", state), 1200);
                }
                if input.key_pressed(egui::Key::V) {
                    self.config.video_flip_vertical = !self.config.video_flip_vertical;
                    let mut fx = crate::engine::VideoEffectsConfig::default();
                    fx.flip_horizontal = self.config.video_flip_horizontal;
                    fx.flip_vertical = self.config.video_flip_vertical;
                    fx.deband = self.config.video_deband;
                    fx.lut_file = self.config.lut_file.clone();
                    player.set_video_filter(&fx.build_video_filter_string());
                    let state = if self.config.video_flip_vertical { "ON" } else { "OFF" };
                    self.osd.show(format!("Vertical Flip: {}", state), 1200);
                }
                if input.key_pressed(egui::Key::U) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("3D LUT File (*.cube)", &["cube"])
                        .pick_file()
                    {
                        self.config.lut_file = Some(path.to_string_lossy().to_string());
                        let mut fx = crate::engine::VideoEffectsConfig::default();
                        fx.lut_file = self.config.lut_file.clone();
                        fx.deband = self.config.video_deband;
                        fx.flip_horizontal = self.config.video_flip_horizontal;
                        fx.flip_vertical = self.config.video_flip_vertical;
                        player.set_video_filter(&fx.build_video_filter_string());
                        self.osd.show("🎨 3D LUT: Applied".to_string(), 1500);
                    }
                }
            }

            // ── Ctrl+Alt Combinations ─────────────────────────────────────────
            if !wants_kb && input.modifiers.ctrl && input.modifiers.alt {
                if input.key_pressed(egui::Key::S) && !input.modifiers.shift {
                    self.config.skip_intro_enabled = !self.config.skip_intro_enabled;
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                    let st = if self.config.skip_intro_enabled { "ON" } else { "OFF" };
                    self.osd.show(format!("Auto-Skip Intro: {}", st), 1500);
                }
                if input.key_pressed(egui::Key::D) && !input.modifiers.shift {
                    self.config.video_deband = !self.config.video_deband;
                    let mut fx = crate::engine::VideoEffectsConfig::default();
                    fx.deband = self.config.video_deband;
                    fx.flip_horizontal = self.config.video_flip_horizontal;
                    fx.flip_vertical = self.config.video_flip_vertical;
                    fx.lut_file = self.config.lut_file.clone();
                    player.set_video_filter(&fx.build_video_filter_string());
                    let state = if self.config.video_deband { "ON" } else { "OFF" };
                    self.osd.show(format!("Deband Filter: {}", state), 1200);
                }
                if input.key_pressed(egui::Key::B) && !input.modifiers.shift {
                    self.boss_key_dialog.trigger_boss_key(player, ctx, self.parent_hwnd, self.config.system_tray_enabled);
                }
                if input.key_pressed(egui::Key::C) {
                    center_window_requested = true;
                }
                if input.key_pressed(egui::Key::Num2) {
                    self.video_wall_matrix.is_open = !self.video_wall_matrix.is_open;
                }
                if input.key_pressed(egui::Key::Num3) {
                    self.stereo_3d_dialog.is_open = !self.stereo_3d_dialog.is_open;
                }
                if input.key_pressed(egui::Key::Num6) {
                    self.ai_audio.is_open = !self.ai_audio.is_open;
                }
                if input.key_pressed(egui::Key::Num7) {
                    self.loudness_radar.is_open = !self.loudness_radar.is_open;
                }
                if input.key_pressed(egui::Key::Num0) {
                    self.cinema_matte.is_open = !self.cinema_matte.is_open;
                }
                if input.key_pressed(egui::Key::P) {
                    self.pitch_formant.is_open = !self.pitch_formant.is_open;
                }
                if input.key_pressed(egui::Key::J) {
                    self.chapter_marker_dialog.is_open = !self.chapter_marker_dialog.is_open;
                }
                if input.key_pressed(egui::Key::Y) {
                    self.playback_history.is_open = !self.playback_history.is_open;
                }
                if input.key_pressed(egui::Key::W) {
                    self.web_remote.is_open = !self.web_remote.is_open;
                }
                if input.key_pressed(egui::Key::M) {
                    self.zoom_magnifier.is_open = !self.zoom_magnifier.is_open;
                }
                if input.key_pressed(egui::Key::I) {
                    self.radio_directory.is_open = !self.radio_directory.is_open;
                }
                if input.key_pressed(egui::Key::F) {
                    self.damaged_file_repair.is_open = !self.damaged_file_repair.is_open;
                }
                if input.key_pressed(egui::Key::H) {
                    self.binaural_crossfeed.is_open = !self.binaural_crossfeed.is_open;
                }
                if input.key_pressed(egui::Key::K) {
                    if input.modifiers.shift {
                        self.boss_key_dialog.is_open = !self.boss_key_dialog.is_open;
                    } else {
                        self.boss_key_dialog.trigger_boss_key(player, ctx, self.parent_hwnd, self.config.system_tray_enabled);
                    }
                }
            }

            if !wants_kb && input.modifiers.shift && input.modifiers.alt && !input.modifiers.ctrl && !input.modifiers.command {
                if input.key_pressed(egui::Key::D) {
                    let next = player.adjust_audio_delay(-0.5);
                    self.config.audio_delay = next;
                    let ms = (next * 1000.0).round() as i64;
                    self.osd.show_audio_delay_change(ms, -500);
                    ctx.request_repaint();
                }
                if input.key_pressed(egui::Key::F) {
                    let next = player.adjust_audio_delay(0.5);
                    self.config.audio_delay = next;
                    let ms = (next * 1000.0).round() as i64;
                    self.osd.show_audio_delay_change(ms, 500);
                    ctx.request_repaint();
                }
            }

            // ── Shift Navigation & Audio/Video Adjustments ─────────────────────
            if !wants_kb && input.modifiers.shift && !input.modifiers.ctrl && !input.modifiers.alt {
                if input.key_pressed(egui::Key::A) {
                    snap_aspect_ratio_requested = true;
                }
                if input.key_pressed(egui::Key::C) {
                    let is_crop = player.toggle_crop_fill();
                    self.config.aspect_ratio = if is_crop { "crop_fill".to_string() } else { "auto".to_string() };
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                    let msg = if is_crop { "Crop to Fill: ON (Zero Black Bars)" } else { "Aspect Ratio: Auto (Fit to Screen)" };
                    self.osd.show(msg.to_string(), 1500);
                }
                if input.key_pressed(egui::Key::OpenBracket) {
                    let next = player.adjust_audio_delay(-0.1);
                    self.config.audio_delay = next;
                    let ms = (next * 1000.0).round() as i64;
                    self.osd.show_audio_delay_change(ms, -100);
                    ctx.request_repaint();
                }
                if input.key_pressed(egui::Key::CloseBracket) {
                    let next = player.adjust_audio_delay(0.1);
                    self.config.audio_delay = next;
                    let ms = (next * 1000.0).round() as i64;
                    self.osd.show_audio_delay_change(ms, 100);
                    ctx.request_repaint();
                }
                if input.key_pressed(egui::Key::Backslash) {
                    let prev_ms = (stats.audio_delay * 1000.0).round() as i64;
                    player.set_audio_delay(0.0);
                    self.config.audio_delay = 0.0;
                    self.osd.show_audio_delay_change(0, -prev_ms);
                    ctx.request_repaint();
                }
                if input.key_pressed(egui::Key::P) && !wants_kb {
                    self.bookmark_mgr.add_bookmark(stats.time_pos, Some(format!("[SKIP] Marker at {}", format_time(stats.time_pos))));
                    self.osd.show(format!("Skip Bookmark Added at {}", format_time(stats.time_pos)), 1800);
                }
                if input.key_pressed(egui::Key::B) {
                    if let Some(target) = self.bookmark_mgr.prev_bookmark(stats.time_pos) {
                        player.seek_absolute(target);
                        self.osd.show(format!("Jump to Prev Bookmark: {}", format_time(target)), 1200);
                    }
                }
                if input.key_pressed(egui::Key::Delete) {
                    let path_opt = {
                        let pl = self.playlist_lock();
                        pl.current_index.and_then(|idx| pl.items.get(idx).map(|it| it.path.clone()))
                    };
                    if let Some(path) = path_opt {
                        self.pending_delete_confirm = Some(path);
                    }
                }
            }

            // ── Custom Rebindable Playback & Navigation Actions (works with any modifier combo) ──
            if !wants_kb {
                use crate::ui::shortcuts_dialog::{effective_shortcut, is_action_pressed};

                if effective_shortcut(&self.config, "play_pause").eq_ignore_ascii_case("Space") {
                    if !input.modifiers.ctrl && !input.modifiers.alt && !input.modifiers.command {
                        if input.key_down(egui::Key::Space) {
                            if self.space_press_start.is_none() {
                                self.space_press_start = Some(std::time::Instant::now());
                            }
                            if let Some(press_start) = self.space_press_start {
                                if press_start.elapsed().as_secs_f32() >= 0.30
                                    && !self.speed_hold_active
                                    && !stats.is_paused
                                    && !stats.is_idle
                                {
                                    self.speed_hold_active = true;
                                    self.speed_hold_original = stats.speed;
                                    player.set_speed(2.0);
                                    ctx.request_repaint();
                                }
                            }
                        }
                        if input.key_released(egui::Key::Space) {
                            if self.speed_hold_active {
                                self.speed_hold_active = false;
                                player.set_speed(self.speed_hold_original);
                                self.space_press_start = None;
                                ctx.request_repaint();
                            } else if self.space_press_start.is_some() {
                                self.space_press_start = None;
                                if stats.is_idle {
                                    if let Some(target) = self.get_idle_play_target() {
                                        open_file_path = Some(target);
                                    } else if let Some(file) = rfd::FileDialog::new().pick_file() {
                                        open_file_path = Some(file);
                                    }
                                } else {
                                    player.toggle_pause();
                                    let is_paused = !stats.is_paused;
                                    self.osd.show_play_pause(is_paused);
                                }
                            }
                        }
                    }
                } else if is_action_pressed(&input, &self.config, "play_pause") {
                    if stats.is_idle {
                        if let Some(target) = self.get_idle_play_target() {
                            open_file_path = Some(target);
                        } else if let Some(file) = rfd::FileDialog::new().pick_file() {
                            open_file_path = Some(file);
                        }
                    } else {
                        player.toggle_pause();
                        self.osd.show_play_pause(!stats.is_paused);
                    }
                }

                if is_action_pressed(&input, &self.config, "toggle_pip") {
                    toggle_pip_requested = true;
                }
                if is_action_pressed(&input, &self.config, "cycle_audio") {
                    player.cycle_audio_track();
                    self.osd.show("Cycled Audio Stream".to_string(), 1500);
                }
                if is_action_pressed(&input, &self.config, "seek_back_long") {
                    player.seek_relative(-60.0);
                    self.osd.show_seek(stats.time_pos - 60.0, stats.duration, Some(-60.0));
                }
                if is_action_pressed(&input, &self.config, "seek_fwd_long") {
                    player.seek_relative(60.0);
                    self.osd.show_seek(stats.time_pos + 60.0, stats.duration, Some(60.0));
                }
                if is_action_pressed(&input, &self.config, "sub_word_hud") && !stats.is_idle && !stats.file_path.is_empty() {
                    toggle_word_hud_key = true;
                }
                if is_action_pressed(&input, &self.config, "seek_back") {
                    let step = if self.config.adaptive_seek { (stats.duration * 0.01).clamp(2.0, 10.0) } else { self.config.seek_step_short };
                    player.seek_relative(-step);
                    self.osd.show_seek(stats.time_pos - step, stats.duration, Some(-step));
                    ripple_seek_trigger = Some((false, step));
                    ctx.request_repaint();
                }
                if is_action_pressed(&input, &self.config, "seek_fwd") {
                    let step = if self.config.adaptive_seek { (stats.duration * 0.01).clamp(2.0, 10.0) } else { self.config.seek_step_short };
                    player.seek_relative(step);
                    self.osd.show_seek(stats.time_pos + step, stats.duration, Some(step));
                    ripple_seek_trigger = Some((true, step));
                    ctx.request_repaint();
                }
                if is_action_pressed(&input, &self.config, "volume_up") {
                    let next_vol = (stats.volume + 5.0).clamp(0.0, self.config.volume_boost_limit);
                    player.set_volume(next_vol);
                    self.config.volume = next_vol;
                    self.osd.show_volume(next_vol, stats.is_muted);
                }
                if is_action_pressed(&input, &self.config, "volume_down") {
                    let next_vol = (stats.volume - 5.0).clamp(0.0, self.config.volume_boost_limit);
                    player.set_volume(next_vol);
                    self.config.volume = next_vol;
                    self.osd.show_volume(next_vol, stats.is_muted);
                }
                if is_action_pressed(&input, &self.config, "toggle_mute") {
                    player.toggle_mute();
                    self.osd.show_volume(stats.volume, !stats.is_muted);
                }
                if is_action_pressed(&input, &self.config, "speed_reset") {
                    player.reset_speed();
                    self.config.playback_speed = 1.0;
                    self.osd.show("Speed: 1.00x (Normal)".to_string(), 1200);
                }
                if is_action_pressed(&input, &self.config, "speed_down") {
                    let new_spd = (stats.speed - 0.1).clamp(0.1, 4.0);
                    player.set_speed(new_spd);
                    self.config.playback_speed = new_spd;
                    self.osd.show(format!("Speed: {:.2}x", new_spd), 1200);
                }
                if is_action_pressed(&input, &self.config, "speed_up") {
                    let new_spd = (stats.speed + 0.1).clamp(0.1, 4.0);
                    player.set_speed(new_spd);
                    self.config.playback_speed = new_spd;
                    self.osd.show(format!("Speed: {:.2}x", new_spd), 1200);
                }
                if is_action_pressed(&input, &self.config, "add_bookmark") {
                    self.bookmark_mgr.add_bookmark(stats.time_pos, None);
                    self.osd.show(format!("Bookmark Added at {}", format_time(stats.time_pos)), 1500);
                }
                if is_action_pressed(&input, &self.config, "next_bookmark") {
                    if let Some(target) = self.bookmark_mgr.next_bookmark(stats.time_pos) {
                        player.seek_absolute(target);
                        self.osd.show(format!("Jump to Next Bookmark: {}", format_time(target)), 1200);
                    }
                }
                if is_action_pressed(&input, &self.config, "prev_bookmark") {
                    if let Some(target) = self.bookmark_mgr.prev_bookmark(stats.time_pos) {
                        player.seek_absolute(target);
                        self.osd.show(format!("Jump to Prev Bookmark: {}", format_time(target)), 1200);
                    }
                }
                if is_action_pressed(&input, &self.config, "skip_intro") {
                    do_skip_intro_key = true;
                }
                if is_action_pressed(&input, &self.config, "playlist_shuffle") {
                    self.playlist.lock().unwrap().shuffle_items();
                    self.osd.show("🔀 Playlist Shuffled".to_string(), 1200);
                }
                if is_action_pressed(&input, &self.config, "prev_track") {
                    if let Some(prev) = self.playlist_lock().previous() {
                        open_file_path = Some(prev);
                    }
                }
                if is_action_pressed(&input, &self.config, "next_track") {
                    if let Some(next) = self.playlist_lock().next() {
                        open_file_path = Some(next);
                    }
                }
                if is_action_pressed(&input, &self.config, "sub_delay_faster") {
                    let next = player.adjust_subtitle_delay(-0.5);
                    self.osd.show_sub_delay_change(next, -0.5);
                    ctx.request_repaint();
                }
                if is_action_pressed(&input, &self.config, "sub_delay_slower") {
                    let next = player.adjust_subtitle_delay(0.5);
                    self.osd.show_sub_delay_change(next, 0.5);
                    ctx.request_repaint();
                }
                if is_action_pressed(&input, &self.config, "sub_delay_reset") {
                    let prev = stats.subtitle_delay;
                    player.set_subtitle_delay(0.0);
                    self.osd.show_sub_delay_change(0.0, -prev);
                    ctx.request_repaint();
                }
            }

            // ── Remaining Guarded Non-Rebound Shortcuts ──
            if !wants_kb && !input.modifiers.ctrl && !input.modifiers.alt && !input.modifiers.command {
                // Enter / Return: Toggle Fullscreen (Keep Aspect Ratio)
                if input.key_pressed(egui::Key::Enter) {
                    toggle_fullscreen_requested = true;
                }

                // Subtitle Sync: [ (Faster -0.05s), ] (Slower +0.05s), \ (Reset 0.0s)
                if !input.modifiers.shift {
                    if input.key_pressed(egui::Key::OpenBracket) {
                        let next = player.adjust_subtitle_delay(-0.1);
                        self.osd.show_sub_delay_change(next, -0.1);
                    }
                    if input.key_pressed(egui::Key::CloseBracket) {
                        let next = player.adjust_subtitle_delay(0.1);
                        self.osd.show_sub_delay_change(next, 0.1);
                    }
                    if input.key_pressed(egui::Key::Backslash) {
                        let prev = stats.subtitle_delay;
                        player.set_subtitle_delay(0.0);
                        self.osd.show_sub_delay_change(0.0, -prev);
                    }
                }

                // Q: Reset Video Color adjustments (Brightness, Contrast, Saturation, Hue) to 100%
                if input.key_pressed(egui::Key::Q) && !input.modifiers.shift {
                    self.config.video_brightness = 100.0;
                    self.config.video_contrast = 100.0;
                    self.config.video_saturation = 100.0;
                    self.config.video_hue = 0.0;
                    player.reset_video_colors();
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                    self.osd.show("Video Colors: Reset to 100% Default".to_string(), 1500);
                }

                // L: Toggle Bookmark Overlay
                if input.key_pressed(egui::Key::L) && !input.modifiers.shift {
                    self.show_bookmark_overlay = !self.show_bookmark_overlay;
                }

                // G: Jump Time Dialog
                if input.key_pressed(egui::Key::G) && !input.modifiers.shift {
                    self.show_jump_time_dialog = !self.show_jump_time_dialog;
                }

                // T: Skin / Theme Cycling
                if input.key_pressed(egui::Key::T) && !input.modifiers.shift {
                    self.config.theme_mode = self.config.theme_mode.next();
                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                    VortexTheme::apply(ctx, self.config.theme_mode);
                    self.osd.show(format!("Skin: {}", self.config.theme_mode.display_name()), 1500);
                }

                // Chapter Navigation: H (Next Chapter), Shift+H (Previous Chapter)
                // ([ and ] are dedicated to subtitle sync above.)
                if input.key_pressed(egui::Key::H) && !input.modifiers.shift && !input.modifiers.command {
                    player.next_chapter();
                    self.osd.show("Next Chapter ⏭".to_string(), 1200);
                }
                if input.key_pressed(egui::Key::H) && input.modifiers.shift && !input.modifiers.command {
                    player.prev_chapter();
                    self.osd.show("Previous Chapter ⏮".to_string(), 1200);
                }

                // Frame Step Backward (when paused): D (Forward uses '.' / 'E' configured shortcut; 'F' stays fullscreen)
                if stats.is_paused && !input.modifiers.shift {
                    if input.key_pressed(egui::Key::D) {
                        player.step_frame_backward();
                        self.osd.show(format!("Frame Step -1 ({})", format_time(stats.time_pos)), 1000);
                    }
                }

                // Fine Subtitle Sync with Shift: Shift+> / Shift+<
                if input.modifiers.shift {
                    if input.key_pressed(egui::Key::Period) {
                        let next = player.adjust_subtitle_delay(-0.1);
                        self.osd.show_sub_delay_change(next, -0.1);
                        ctx.request_repaint();
                    }
                    if input.key_pressed(egui::Key::Comma) {
                        let next = player.adjust_subtitle_delay(0.1);
                        self.osd.show_sub_delay_change(next, 0.1);
                        ctx.request_repaint();
                    }
                }

                // Audio Delay Shortcuts:
                // Shift+D : Audio Sync -100ms
                // Shift+F : Audio Sync +100ms
                if input.modifiers.shift && !input.modifiers.ctrl && !input.modifiers.alt {
                    if input.key_pressed(egui::Key::D) {
                        let next = player.adjust_audio_delay(-0.1);
                        self.config.audio_delay = next;
                        let ms = (next * 1000.0).round() as i64;
                        self.osd.show_audio_delay_change(ms, -100);
                        ctx.request_repaint();
                    }
                    if input.key_pressed(egui::Key::F) {
                        let next = player.adjust_audio_delay(0.1);
                        self.config.audio_delay = next;
                        let ms = (next * 1000.0).round() as i64;
                        self.osd.show_audio_delay_change(ms, 100);
                        ctx.request_repaint();
                    }
                }

                // Home / End: Playlist Track First / Last
                if input.key_pressed(egui::Key::Home) {
                    let mut pl = self.playlist_lock();
                    if !pl.items.is_empty() {
                        pl.current_index = Some(0);
                        open_file_path = Some(pl.items[0].path.clone());
                    }
                }
                if input.key_pressed(egui::Key::End) {
                    let mut pl = self.playlist_lock();
                    if !pl.items.is_empty() {
                        let last_idx = pl.items.len() - 1;
                        pl.current_index = Some(last_idx);
                        open_file_path = Some(pl.items[last_idx].path.clone());
                    }
                }

                // Delete: Remove currently playing track from playlist only (keeps file on disk)
                if input.key_pressed(egui::Key::Delete) && !input.modifiers.shift {
                    let (title, next_path) = {
                        let mut pl = self.playlist.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(idx) = pl.current_index {
                            if idx < pl.items.len() {
                                let item = pl.items.remove(idx);
                                let next = pl.next();
                                (Some(item.title), next)
                            } else {
                                (None, None)
                            }
                        } else {
                            (None, None)
                        }
                    };
                    if let Some(title) = title {
                        self.osd.show(format!("Removed from playlist: {}", title), 1500);
                        if let Some(next_path) = next_path {
                            open_file_path = Some(next_path);
                        } else {
                            player.stop();
                        }
                    }
                }

                // Percentage Jump: 0..9
                if !input.modifiers.shift {
                    let pct_keys = [
                        (egui::Key::Num0, 0),
                        (egui::Key::Num1, 10),
                        (egui::Key::Num2, 20),
                        (egui::Key::Num3, 30),
                        (egui::Key::Num4, 40),
                        (egui::Key::Num5, 50),
                        (egui::Key::Num6, 60),
                        (egui::Key::Num7, 70),
                        (egui::Key::Num8, 80),
                        (egui::Key::Num9, 90),
                    ];
                    for (k, pct) in pct_keys {
                        if input.key_pressed(k) {
                            if stats.duration > 0.0 {
                                let target = (pct as f64 / 100.0) * stats.duration;
                                player.seek_absolute(target);
                                self.osd.show_jump_percent(pct, target);
                            }
                            break;
                        }
                    }
                }
            }
        }


        if let Some((is_fwd, step)) = ripple_seek_trigger {
            self.trigger_ripple_seek(is_fwd, step);
        }

        if toggle_fullscreen_requested {
            self.toggle_fullscreen(ctx);
        }
        if exit_fullscreen_requested {
            self.set_fullscreen(ctx, false);
        }
        if toggle_pip_requested {
            self.toggle_pip(ctx);
        }
        if toggle_playlist_unified_requested {
            self.toggle_playlist_unified(ctx);
        }
        if let Some(factor) = window_resize_preset {
            if let Ok(ref player) = self.player {
                let stats = player.stats();
                self.resize_window_to_preset(ctx, factor, &stats);
            }
        }
        if center_window_requested {
            self.center_window_with_monitor_aspect_ratio(ctx);
        }
        if snap_aspect_ratio_requested {
            self.snap_window_to_video_aspect_ratio(ctx);
        }
        if toggle_word_hud_key {
            self.toggle_subtitle_word_hud(ctx, stats, false);
        }

        if let Some(path) = open_file_path {
            self.open_media_file(path);
        }
        if let Some(folder) = open_folder_path {
            self.open_folder(folder);
        }
        if do_skip_intro_key {
            let stats = self.player.as_ref().ok().map(|p| p.stats()).unwrap_or_default();
            self.skip_intro_or_op(&stats);
        }
        if do_close_file {
            self.close_current_media(stats, ctx);
        }
    }

    pub fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
        let mut dropped_paths: Vec<PathBuf> = ctx
            .input(|i| i.raw.dropped_files.clone())
            .into_iter()
            .map(|f| f.path().to_path_buf())
            .filter(|p| !p.as_os_str().is_empty())
            .collect();
        #[cfg(target_os = "linux")]
        {
            dropped_paths.extend(crate::platform::take_wayland_dropped_files());
        }
        for path in dropped_paths {
            if path.is_dir() {
                self.open_folder(path);
            } else if is_subtitle_file(&path) {
                if let Ok(ref player) = self.player {
                    player.set_property_string("sub-visibility", "yes");
                    if path.to_string_lossy().ends_with(".smi") {
                        if let Ok(srt) = SamiParser::load_sami_file_as_srt(&path) {
                            let temp_srt = std::env::temp_dir().join("vortex_drag_smi.srt");
                            let _ = std::fs::write(&temp_srt, srt);
                            player.load_external_subtitle(&temp_srt.to_string_lossy());
                        }
                    } else {
                        player.load_external_subtitle(&path.to_string_lossy());
                    }
                    self.subtitle_explorer.load_file(&path);
                    self.osd.show(format!("Loaded & Selected Subtitle: {}", path.file_name().unwrap_or_default().to_string_lossy()), 2000);
                }
                self.record_external_media_file(&path, false);
            } else if path.extension().and_then(|e| e.to_str()).map_or(false, |e| e.eq_ignore_ascii_case("lrc")) {
                if self.lyrics_overlay.load_from_file(&path) {
                    self.osd.show(format!("Loaded Lyrics: {}", path.file_name().unwrap_or_default().to_string_lossy()), 2000);
                }
            } else if is_media_file(&path) {
                let is_audio_ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map_or(false, |e| {
                        crate::platform::AUDIO_EXTENSIONS
                            .iter()
                            .any(|ext| ext.trim_start_matches('.').eq_ignore_ascii_case(e))
                    });
                let has_active_video = self
                    .player
                    .as_ref()
                    .ok()
                    .map_or(false, |p| {
                        let s = p.stats();
                        !s.is_idle && s.video_width > 0
                    });
                if is_audio_ext && has_active_video {
                    if let Ok(ref player) = self.player {
                        player.load_external_audio(&path.to_string_lossy());
                        self.osd.show(
                            format!("Loaded & Selected Audio: {}", path.file_name().unwrap_or_default().to_string_lossy()),
                            2000,
                        );
                    }
                    self.record_external_media_file(&path, true);
                } else {
                    self.open_media_file(path);
                }
            }
        }
    }

    pub fn check_ab_loop_and_resume(&mut self) {
        if let Ok(ref player) = self.player {
            let stats = player.stats();

            let is_song_mode = MusicBackgroundView::is_song(&stats);

            // Deferred seek if mpv did not jump to resume position on start (videos only)
            if !is_song_mode {
                if let Some((ref pending_path, pending_pos)) = self.pending_resume {
                    let cur_canon = crate::engine::player::canonical_media_key(&stats.file_path);
                    let pen_canon = crate::engine::player::canonical_media_key(pending_path);
                    if cur_canon == pen_canon && stats.duration > 0.0 && !stats.is_idle {
                        if (stats.time_pos - pending_pos).abs() <= 2.5 || stats.time_pos >= pending_pos - 0.5 {
                            // File reached the resume position
                            self.pending_resume = None;
                            self.pending_resume_seek_at = None;
                            self.pending_resume_attempts = 0;
                        } else if stats.time_pos >= 0.2 || self.media_load_start.elapsed().as_secs_f64() >= 4.0 {
                            let ready_to_retry = self.pending_resume_seek_at
                                .map(|t| t.elapsed().as_secs_f64() >= 0.75)
                                .unwrap_or(true);
                            if ready_to_retry {
                                if self.pending_resume_attempts < 5 {
                                    player.seek_absolute(pending_pos);
                                    self.pending_resume_seek_at = Some(std::time::Instant::now());
                                    self.pending_resume_attempts += 1;
                                } else {
                                    // Give up after 5 retries so normal playback/saving can proceed
                                    self.pending_resume = None;
                                    self.pending_resume_seek_at = None;
                                    self.pending_resume_attempts = 0;
                                }
                            }
                        }
                    }
                }
            } else {
                self.pending_resume = None;
                self.pending_resume_seek_at = None;
                self.pending_resume_attempts = 0;
            }

            // A-B Loop Repeat Enforcement
            if self.bookmark_mgr.ab_loop.is_active {
                if let (Some(a), Some(b)) = (self.bookmark_mgr.ab_loop.point_a, self.bookmark_mgr.ab_loop.point_b) {
                    if stats.time_pos >= b {
                        player.seek_absolute(a);
                    }
                }
            }

            // Automatic Bookmark & Skip Interval Skipping
            if let Some((target_time, label)) = self.bookmark_mgr.should_skip(stats.time_pos) {
                player.seek_absolute(target_time);
                self.osd.show(format!("[Auto-Skip] Skipped: {} ⏭", label), 2000);
            }

            // Anime OP/ED & Intro/Outro Auto-Skip Engine
            if self.config.skip_intro_enabled && stats.duration > 0.0 {
                // If playback sought backwards by > 2.0s, reset skip throttle so re-entered skip zones can fire again
                if stats.time_pos < self.intro_last_time_pos - 2.0 {
                    self.bookmark_mgr.last_skipped_time = -100.0;
                    self.last_skipped_chapter_index = None;
                }

                // 1. Chapter-based auto-skip using saved chapter title keywords
                if self.config.skip_chapters_enabled && !stats.chapters.is_empty() {
                    let mut found_skip = None;
                    for (i, c) in stats.chapters.iter().enumerate() {
                        let c_start = c.time_pos;
                        let c_end = if let Some(next_c) = stats.chapters.get(i + 1) {
                            next_c.time_pos
                        } else if stats.duration > c_start {
                            stats.duration
                        } else {
                            c_start + 90.0
                        };

                        if c_end <= c_start {
                            continue;
                        }

                        if self.config.matches_skip_chapter(&c.title) {
                            let in_chapter = stats.time_pos >= c_start && stats.time_pos < c_end;
                            if in_chapter {
                                let crossed_into = self.intro_last_time_pos < c_start && stats.time_pos >= c_start;
                                let near_start = stats.time_pos < (c_start + 2.5).min(c_end - 0.2);
                                let not_yet_skipped = self.last_skipped_chapter_index != Some(c.index);

                                if (crossed_into || near_start) && not_yet_skipped {
                                    found_skip = Some((i, c.clone(), c_end));
                                    break;
                                }
                            }
                        }
                    }

                    if let Some((idx, ch, _)) = found_skip {
                        // Find next chapter that is NOT marked for skipping
                        let mut target_ch = None;
                        for next_c in stats.chapters.iter().skip(idx + 1) {
                            if !self.config.matches_skip_chapter(&next_c.title) {
                                target_ch = Some(next_c);
                                break;
                            }
                        }

                        let (target_pos, label) = if let Some(target) = target_ch {
                            (target.time_pos, target.title.clone())
                        } else {
                            // Last chapter or all remaining chapters are skippable (e.g. ED + Credits)
                            ((stats.duration - 0.5).max(0.0), "End of File".to_string())
                        };

                        if (self.bookmark_mgr.last_skipped_time - target_pos).abs() > 1.5 {
                            self.last_skipped_chapter_index = Some(ch.index);
                            self.bookmark_mgr.last_skipped_time = target_pos;
                            player.seek_absolute(target_pos);
                            let msg = if label == "End of File" {
                                format!("[Auto-Skip] Skipped {}: reached end of file ⏭", ch.title)
                            } else {
                                format!("[Auto-Skip] Skipped {}: jumped to {} ⏭", ch.title, label)
                            };
                            self.osd.show(msg, 2000);
                        }
                    } else {
                        // Reset tracked skip chapter once playback has moved outside it
                        if let Some(skipped_idx) = self.last_skipped_chapter_index {
                            if let Some(ch) = stats.chapters.iter().find(|c| c.index == skipped_idx) {
                                let c_end = stats.chapters.iter().find(|n| n.index == ch.index + 1)
                                    .map(|n| n.time_pos)
                                    .unwrap_or(stats.duration);
                                if stats.time_pos < ch.time_pos - 1.0 || stats.time_pos >= c_end {
                                    self.last_skipped_chapter_index = None;
                                }
                            } else {
                                self.last_skipped_chapter_index = None;
                            }
                        }
                    }
                }

                // 2. Fixed intro duration skip at start (skip_intro_at_start flag)
                if self.config.skip_intro_at_start && self.config.skip_intro_sec > 0.0 && stats.time_pos < 1.0 {
                    if (self.bookmark_mgr.last_skipped_time - self.config.skip_intro_sec).abs() > 2.0 {
                        self.bookmark_mgr.last_skipped_time = self.config.skip_intro_sec;
                        player.seek_absolute(self.config.skip_intro_sec);
                        let msg = format!("[Auto-Skip] Skipped Intro ({:.0}s) ⏭", self.config.skip_intro_sec);
                        self.osd.show(msg, 2000);
                    }
                }

                // 3. Fixed ending/outro duration skip at end (skip_ending_at_end flag)
                if self.config.skip_ending_at_end && self.config.skip_outro_sec > 0.0 && stats.duration > self.config.skip_outro_sec + 5.0 {
                    let outro_start = stats.duration - self.config.skip_outro_sec;
                    let crossed_outro = self.intro_last_time_pos < outro_start && stats.time_pos >= outro_start;
                    let near_outro_start = stats.time_pos >= outro_start && stats.time_pos < outro_start + 2.5;
                    if crossed_outro || near_outro_start {
                        if (self.bookmark_mgr.last_skipped_time - stats.duration).abs() > 2.0 {
                            self.bookmark_mgr.last_skipped_time = stats.duration;
                            player.seek_absolute((stats.duration - 0.5).max(0.0));
                            let msg = format!("[Auto-Skip] Skipped Outro ({:.0}s) ⏭", self.config.skip_outro_sec);
                            self.osd.show(msg, 2000);
                        }
                    }
                }

                // 4. Config-saved skip intervals (from Skip Setup table)
                let play_only_ranges: Vec<(f64, f64)> = self
                    .config
                    .skip_intervals
                    .iter()
                    .filter(|iv| iv.enabled && iv.interval_type == "Play only" && iv.length > 0.0)
                    .map(|iv| (iv.start, iv.start + iv.length))
                    .collect();
                if !play_only_ranges.is_empty() {
                    let inside_any = play_only_ranges
                        .iter()
                        .any(|&(s, e)| stats.time_pos >= s && stats.time_pos < e);
                    if !inside_any {
                        let next_start = play_only_ranges
                            .iter()
                            .filter(|&&(s, _)| s > stats.time_pos + 0.1)
                            .map(|&(s, _)| s)
                            .fold(f64::INFINITY, f64::min);
                        if next_start.is_finite() {
                            if (self.bookmark_mgr.last_skipped_time - next_start).abs() > 1.0 {
                                self.bookmark_mgr.last_skipped_time = next_start;
                                player.seek_absolute(next_start);
                            }
                        } else if stats.duration > 0.5 && stats.time_pos < stats.duration - 0.5 {
                            player.seek_absolute((stats.duration - 0.25).max(0.0));
                        }
                    }
                }
                for item in &self.config.skip_intervals {
                    if item.enabled && item.interval_type == "Skip" {
                        let end = item.start + item.length;
                        let crossed = self.intro_last_time_pos < item.start && stats.time_pos >= item.start;
                        let near = stats.time_pos >= item.start && stats.time_pos < (item.start + 2.5).min(end - 0.2);
                        if crossed || near {
                            if (self.bookmark_mgr.last_skipped_time - end).abs() > 2.0 {
                                self.bookmark_mgr.last_skipped_time = end;
                                player.seek_absolute(end);
                                let msg = format!("[Auto-Skip] Skipped interval ({} → {}) ⏭",
                                    crate::bookmark::format_time(item.start),
                                    crate::bookmark::format_time(end));
                                self.osd.show(msg, 2000);
                            }
                        }
                    }
                }
            }

            // Continuously track & save seek timestamp when position changes by > 1.5s (videos only).
            // Never overwrite the saved resume timestamp while a pending resume seek is still in flight.
            if !is_song_mode && self.pending_resume.is_none() && (stats.time_pos - self.last_saved_time_pos).abs() > 1.5 && !stats.file_path.is_empty() && stats.time_pos > 1.0 {
                self.last_saved_time_pos = stats.time_pos;
                let save_pos = if stats.duration > 0.0 && stats.time_pos >= stats.duration - 8.0 {
                    0.0
                } else {
                    stats.time_pos
                };
                self.config.save_resume_time(&stats.file_path, save_pos);
                self.playback_history.update_position(&stats.file_path, stats.time_pos, stats.duration);
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
            }

        }
    }

    /// Display name of the media most recently requested, for error messages.
    fn last_opened_name(&self) -> String {
        self.last_opened_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("media")
            .to_string()
    }

    /// Surface libmpv load failures and recover from a load that never resolves.
    ///
    /// Without this a bad file (unsupported format, unreadable path, decode
    /// error) leaves `is_loading_media` stuck forever, which silently disables
    /// auto-advance and the playlist for the rest of the session while the UI
    /// keeps showing the file as loaded.
    pub fn check_load_errors(&mut self) {
        // Drain every frame: an END_FILE(ERROR) from media that is already
        // playing must not be mistaken for a failure of the *next* load.
        let reported = if let Ok(ref player) = self.player {
            player.take_load_error()
        } else {
            None
        };

        if !self.is_loading_media {
            return;
        }

        if let Some(message) = reported {
            let name = self.last_opened_name();
            self.report_load_failure(format!("Failed to play {}: {}", name, message));
            return;
        }

        // Success: libmpv is decoding the file we asked for, so it is safe to
        // record it as recently played. The path match rejects stale stats from
        // the previous file; requiring actual progress (duration or position)
        // rejects a file libmpv opened but failed to decode before its
        // END_FILE(ERROR) event reached us.
        let expected_path: Option<String> = self
            .pending_history_record
            .as_ref()
            .map(|(expected, _)| expected.clone())
            .or_else(|| {
                self.last_opened_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string())
            });
        let started = if let (Ok(player), Some(expected)) = (&self.player, expected_path.as_deref()) {
            let s = player.stats();
            load_has_started(
                &s.file_path,
                expected,
                s.is_idle,
                s.eof_reached,
                s.duration,
                s.time_pos,
            )
        } else {
            false
        };

        if started {
            self.is_loading_media = false;
            self.commit_pending_history();
            return;
        }

        // Fallback for a load that silently never starts: libmpv returned to
        // idle without ever exposing a file. Generous headroom so buffering a
        // slow but valid source is not misreported as a failure.
        if self.media_load_start.elapsed().as_secs_f64() >= 8.0 {
            let stalled = if let Ok(ref player) = self.player {
                let s = player.stats();
                s.file_path.is_empty() && s.is_idle
            } else {
                true
            };
            if stalled {
                let name = self.last_opened_name();
                self.report_load_failure(format!("Failed to load {}", name));
            }
        }
    }

    /// Persist the current media as recently played/watch history.
    ///
    /// Called only once playback of the requested file is confirmed, so failed
    /// opens never pollute the recent list or inflate the watch count.
    fn commit_pending_history(&mut self) {
        let Some((path, position)) = self.pending_history_record.take() else {
            return;
        };
        self.config.last_played_file = Some(path.clone());
        self.config.add_recent_file(&path);
        self.playback_history.add_entry(&path, position, 0.0);
    }

    /// Clear the stuck "loading" state and surface a failed load to the user.
    fn report_load_failure(&mut self, message: String) {
        self.is_loading_media = false;
        self.pending_resume = None;
        self.pending_history_record = None;
        self.prev_was_playing = false;

        let line = format!("[LOAD ERROR] {}", message);
        crate::log_playback_debug(&line);
        if self.debug_log_entries.len() >= 500 {
            self.debug_log_entries.pop_front();
        }
        self.debug_log_entries.push_back(line);
        self.osd.show(format!("⚠ {}", message), 6000);
    }

    pub fn check_auto_advance(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        // Never auto-advance if an initial file or media is currently loading
        if self.pending_initial_file.is_some() || self.is_loading_media {
            return None;
        }

        if let Ok(ref player) = self.player {
            if player.is_manually_stopped() {
                self.prev_was_playing = false;
                return None;
            }
            let stats = player.stats();
            let is_now_playing = !stats.is_idle && !stats.file_path.is_empty() && stats.duration > 0.0 && !stats.eof_reached;

            if is_now_playing {
                self.prev_was_playing = true;
                self.is_loading_media = false;
                self.has_handled_eof = false;
            } else if self.prev_was_playing && (stats.eof_reached || (stats.duration > 1.0 && stats.time_pos >= stats.duration - 0.35)) {
                self.prev_was_playing = false;
                self.has_handled_eof = true;

                // Move to next track in playlist (handles RepeatTrack, RepeatAll, Shuffle, and sequential progression)
                if let Some(next) = self.playlist.lock().unwrap().next() {
                    return Some(next);
                }

                // Check if sleep timer was set for end of playlist
                if self.sleep_timer.active && self.sleep_timer.trigger_on_playlist_end {
                    let action = self.sleep_timer.completion_action;
                    self.sleep_timer.cancel();
                    player.pause();
                    self.osd.show(format!("🌙 Sleep Timer Triggered (Playlist End): {}", action.label()), 3000);
                    if action == crate::engine::PlaybackCompletionAction::ExitPlayer {
                        self.allow_close_to_exit = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    } else {
                        self.sleep_timer.execute_system_action();
                    }
                }

                // If playlist has reached its end with RepeatMode::Off, apply configured end action
                match self.config.playlist_end_action {
                    PlaylistEndAction::RepeatPlaylist => {
                        if !self.playlist.lock().unwrap().items.is_empty() {
                            return self.playlist.lock().unwrap().play_index(0);
                        }
                    }
                    PlaylistEndAction::StopPlayback | PlaylistEndAction::Stop => {}
                    PlaylistEndAction::CloseApplication | PlaylistEndAction::ClosePlayer => {
                        self.allow_close_to_exit = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    PlaylistEndAction::SleepPC => {
                        #[cfg(windows)]
                        {
                            let _ = crate::platform::silent_command("rundll32.exe")
                                .args(["powrprof.dll,SetSuspendState", "0,1,0"])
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
                    PlaylistEndAction::ShutdownPC => {
                        #[cfg(windows)]
                        {
                            let _ = crate::platform::silent_command("shutdown")
                                .args(["/s", "/t", "60", "/c", "VortexPlayer: Playlist completed. System will shut down in 60 seconds."])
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
                    PlaylistEndAction::ShowHomeScreen => {
                        player.close_media();
                    }
                }
            } else if !self.has_handled_eof && !self.prev_was_playing && stats.eof_reached && !stats.file_path.is_empty() {
                self.has_handled_eof = true;
                // If EOF was reached while minimized and prev_was_playing wasn't captured
                let mut pl = self.playlist.lock().unwrap();
                if !pl.is_empty() {
                    return pl.next();
                }
            }
        }
        None
    }
}

impl VortexApp {
    pub fn get_idle_play_target(&self) -> Option<PathBuf> {
        // 1. Current item in playlist if available
        if let Some(item) = self.playlist.lock().unwrap().current_item() {
            if item.path.exists() {
                return Some(item.path.clone());
            }
        }
        // 2. First item in playlist
        if let Some(item) = self.playlist.lock().unwrap().items.first() {
            if item.path.exists() {
                return Some(item.path.clone());
            }
        }
        // 3. Most recent item from playback history
        if let Some(entry) = self.playback_history.entries.iter().map(|e| PathBuf::from(&e.file_path)).find(|p| p.exists()) {
            return Some(entry);
        }
        // 4. Most recent item from recent_files
        if let Some(p) = self.config.recent_files.iter().map(PathBuf::from).find(|p| p.exists()) {
            return Some(p);
        }
        // 5. Last played file
        if let Some(ref last) = self.config.last_played_file {
            let p = PathBuf::from(last);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    /// Toggle the floating subtitle lookup HUD for the active subtitle cue (pausing playback if playing).
    fn toggle_subtitle_word_hud(&mut self, ctx: &egui::Context, stats: &MediaStats, open_studio_if_empty: bool) {
        if self.subtitle_lookup.hud_open {
            self.subtitle_lookup.close_hud();
            return;
        }
        let cue = if !stats.current_sub_text.trim().is_empty() {
            stats.current_sub_text.clone()
        } else {
            self.subtitle_lookup.current_text.clone()
        };
        if !cue.trim().is_empty() {
            let loc = crate::ui::subtitle_lookup_dialog::locate_subtitle_words(
                Some(ctx),
                &crate::ui::subtitle_lookup_dialog::SubtitleLocateParams {
                    video_rect: self.last_video_rect,
                    video_width: stats.video_width,
                    video_height: stats.video_height,
                    aspect_ratio: &stats.aspect_ratio,
                    sub_text: &cue,
                    sub_ass: &stats.current_sub_ass,
                    sub_play_res: stats.sub_play_res,
                    sub_ass_style: stats.sub_ass_style,
                    config: &self.config,
                },
            );
            let sz = loc.sub_zone.unwrap_or_else(|| {
                Rect::from_center_size(
                    Pos2::new(loc.pic_rect.center().x, loc.pic_rect.max.y - 60.0),
                    Vec2::new(320.0, 44.0),
                )
            });
            let was_playing = !stats.is_paused;
            self.subtitle_lookup.open_hud_for_sub(ctx, &cue, loc.pic_rect, sz, None, was_playing);
            if was_playing {
                if let Ok(ref player) = self.player {
                    player.pause();
                }
            }
        } else if open_studio_if_empty {
            self.subtitle_lookup.is_open = true;
            self.subtitle_lookup.active_tab = crate::ui::subtitle_lookup_dialog::SubtitleLookupTab::WordLookup;
        } else {
            self.osd.show("No active subtitle line to look up".to_string(), 1400);
        }
    }

    pub fn has_open_dialog(&self) -> bool {
        self.show_library_view
            || self.show_preferences
            || self.show_control_panel
            || self.show_mediainfo_dialog
            || self.show_about_dialog
            || self.show_stream_url_dialog
            || self.show_bookmark_overlay
            || self.show_peq_dialog
            || self.show_sleep_timer_dialog
            || self.show_update_dialog
            || self.show_surround_eq_dialog
            || self.show_capture_dialog
            || self.show_jump_time_dialog
            || self.bookmark_studio.is_open
            || self.subtitle_explorer.is_open
            || self.file_navigator.is_open
            || self.network_browser.is_open
            || self.gif_maker.is_open
            || self.device_capture.is_open
            || self.subtitle_lookup.is_open
            || self.record_dialog.is_open
            || self.contact_sheet_dialog.is_open
            || self.broadcast_dialog.is_open
            || self.stereo_3d_dialog.is_open
            || self.karaoke_studio.is_open
            || self.subtitle_studio.is_open
            || self.screen_capture.is_open
            || self.iptv_guide.is_open
            || self.logo_watermark.is_open
            || self.disc_nav.is_open
            || self.web_remote.is_open
            || self.zoom_magnifier.is_open
            || self.radio_directory.is_open
            || self.damaged_file_repair.is_open
            || self.boss_key_dialog.is_open
            || self.playback_history.is_open
            || self.auto_skip_dialog.is_open
            || self.subtitle_convert_dialog.is_open
            || self.ai_dub_dialog.is_open
            || self.deinterlace_dialog.is_open
            || self.ab_repeat_dialog.is_open
            || self.motion_interpolation.is_open
            || self.color_lut_dialog.is_open
            || self.ai_audio.is_open
            || self.loudness_radar.is_open
            || self.cinema_matte.is_open
            || self.motion_vector_inspector.is_open
            || self.pitch_formant.is_open
            || self.chapter_marker_dialog.is_open
            || self.audio_compressor.is_open
            || self.video_crop.is_open
            || self.goto_frame.is_open
            || self.video_wall_matrix.is_open
            || self.binaural_crossfeed.is_open
            || self.shader_studio.is_open
            || self.subtitle_lookup.hud_open
            || self.show_debug_log_dialog
            || self.shortcuts_dialog.is_open
            || (self.show_mpv_missing_popup && self.player.is_err())
            || (self.stats_for_nerds.is_open && !self.stats_for_nerds.is_pinned)
    }

    #[allow(dead_code)]
    pub fn has_modal_dialog(&self) -> bool {
        self.show_preferences
            || self.show_mediainfo_dialog
            || self.show_about_dialog
            || self.show_stream_url_dialog
            || self.show_jump_time_dialog
            || self.show_capture_dialog
            || self.show_peq_dialog
            || self.auto_skip_dialog.is_open
            || self.playback_history.is_open
            || self.damaged_file_repair.is_open
            || self.boss_key_dialog.is_open
            || self.broadcast_dialog.is_open
            || self.show_debug_log_dialog
    }

    pub fn render_debug_log_dialog(&mut self, ctx: &egui::Context, stats: &MediaStats) {
        if !self.show_debug_log_dialog {
            return;
        }

        let mut is_open = self.show_debug_log_dialog;
        let skin = crate::ui::theme::VortexTheme::get_skin(self.config.theme_mode);

        let mut close_requested = false;

        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_debug_log_window",
            "📋 Playback & Frame Drop Diagnostics Log",
            eframe::egui::Vec2::new(760.0, 520.0),
            false,
            &mut is_open,
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

                // Top Diagnostic Cards Header
                ui.horizontal(|ui| {
                    // Card 1: Dropped Frames
                    let drop_color = if stats.dropped_frames > 0 {
                        egui::Color32::from_rgb(255, 75, 75)
                    } else {
                        egui::Color32::from_rgb(50, 220, 100)
                    };
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_black_alpha(80))
                        .stroke(egui::Stroke::new(1.0, drop_color.linear_multiply(0.5)))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(skin.text_muted, "TOTAL DROPPED");
                                ui.horizontal(|ui| {
                                    ui.colored_label(drop_color, egui::RichText::new(format!("{}", stats.dropped_frames)).strong().size(18.0));
                                    if stats.dropped_frames > 0 {
                                        ui.colored_label(drop_color, "⚠");
                                    } else {
                                        ui.colored_label(drop_color, "✓");
                                    }
                                });
                            });
                        });

                    // Card 2: VO vs Decoder vs Mistimed breakdown
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_black_alpha(80))
                        .stroke(egui::Stroke::new(1.0, skin.border_light))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(skin.text_muted, "DROPS BREAKDOWN");
                                ui.label(egui::RichText::new(format!("VO: {}  |  Dec: {}  |  Mist: {}",
                                    stats.vo_drop_frame_count,
                                    stats.decoder_frame_drop_count,
                                    stats.mistimed_frame_count
                                )).size(13.0));
                            });
                        });

                    // Card 3: A/V Sync Drift & Jitter
                    let drift_ms = stats.avsync_drift * 1000.0;
                    let drift_color = if drift_ms.abs() > 40.0 {
                        egui::Color32::from_rgb(255, 120, 50)
                    } else {
                        skin.text_primary
                    };
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_black_alpha(80))
                        .stroke(egui::Stroke::new(1.0, skin.border_light))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(skin.text_muted, "A/V SYNC DRIFT");
                                ui.colored_label(drift_color, egui::RichText::new(format!("{:+.2} ms", drift_ms)).strong().size(15.0));
                            });
                        });

                    // Card 4: Video Pipeline & HW Decoder
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_black_alpha(80))
                        .stroke(egui::Stroke::new(1.0, skin.border_light))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(skin.text_muted, "HARDWARE & CODEC");
                                let is_hw = !stats.hwdec_current.is_empty() && stats.hwdec_current != "no";
                                let hw_text = if is_hw { "HW-Accel (Active)" } else { "SW-Decoding" };
                                let hw_color = if is_hw { egui::Color32::from_rgb(80, 210, 255) } else { skin.text_muted };
                                ui.colored_label(hw_color, egui::RichText::new(format!("{} | {}", hw_text, if stats.video_codec.is_empty() { "N/A" } else { &stats.video_codec })).size(13.0));
                            });
                        });
                });

                ui.separator();

                // Toolbar Controls
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("Logged Events: {}", self.debug_log_entries.len())).size(11.5).color(skin.text_muted));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_requested = true;
                        }

                        if ui.button("📂 Open Log File").on_hover_text("Open %APPDATA%\\VortexPlayer\\playback_debug.log").clicked() {
                            let debug_path = dirs::data_local_dir()
                                .unwrap_or_else(|| std::env::temp_dir())
                                .join("VortexPlayer")
                                .join("playback_debug.log");
                            #[cfg(windows)]
                            {
                                let _ = crate::platform::silent_command("notepad.exe").arg(&debug_path).spawn();
                            }
                            #[cfg(target_os = "macos")]
                            {
                                let _ = std::process::Command::new("open").arg(&debug_path).spawn();
                            }
                            #[cfg(all(unix, not(target_os = "macos")))]
                            {
                                let mut cmd = std::process::Command::new("xdg-open");
                                crate::platform::strip_appimage_env(&mut cmd);
                                let _ = cmd.arg(&debug_path).spawn();
                            }
                        }

                        if ui.button("📋 Copy All").on_hover_text("Copy all log entries to clipboard").clicked() {
                            let all_text = self.debug_log_entries.iter().cloned().collect::<Vec<_>>().join("\n");
                            ui.ctx().copy_text(all_text);
                            self.osd.show("📋 Debug log copied to clipboard".to_string(), 1500);
                        }

                        if ui.button("🗑 Clear").on_hover_text("Clear in-memory log entries").clicked() {
                            self.debug_log_entries.clear();
                        }
                    });
                });

                ui.separator();

                // Scrollable log area with Monospace font and event color coding
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.debug_log_entries.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.colored_label(skin.text_muted, "No playback events or frame drops recorded yet.");
                                ui.colored_label(skin.text_muted, "Events and frame drops will appear here in real-time as media plays.");
                            });
                        } else {
                            for entry in &self.debug_log_entries {
                                let (color, bold) = if entry.contains("[FRAME DROP DETECTED]") {
                                    (egui::Color32::from_rgb(255, 90, 90), true)
                                } else if entry.contains("[PLAYBACK METRIC]") {
                                    (egui::Color32::from_rgb(110, 200, 255), false)
                                } else if entry.contains("Started playback") {
                                    (egui::Color32::from_rgb(80, 230, 140), true)
                                } else {
                                    (skin.text_primary, false)
                                };

                                let mut text = egui::RichText::new(entry).monospace().size(11.5).color(color);
                                if bold {
                                    text = text.strong();
                                }
                                ui.label(text);
                            }
                        }
                    });
        },
        );

        if close_requested {
            is_open = false;
        }
        self.show_debug_log_dialog = is_open;
    }
}

#[cfg(windows)]
fn is_window_maximized_or_workarea(hwnd: isize, ctx: &egui::Context) -> bool {
    if hwnd != 0 {
        if crate::platform::windows::taskbar::is_in_modal_size() {
            return false;
        }
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsZoomed};

        unsafe {
            if IsZoomed(hwnd as _) != 0 {
                return true;
            }
            let mut w_rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetWindowRect(hwnd as _, &mut w_rect) != 0 {
                let hmon = MonitorFromWindow(hwnd as _, MONITOR_DEFAULTTONEAREST);
                if !hmon.is_null() {
                    let mut mi: MONITORINFO = std::mem::zeroed();
                    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                    if GetMonitorInfoW(hmon, &mut mi) != 0 {
                        let w_width = w_rect.right - w_rect.left;
                        let w_height = w_rect.bottom - w_rect.top;
                        let work_width = mi.rcWork.right - mi.rcWork.left;
                        let work_height = mi.rcWork.bottom - mi.rcWork.top;
                        // Require BOTH origin and size to align with monitor work area within 12px
                        let pos_matches = (w_rect.left - mi.rcWork.left).abs() <= 12 && (w_rect.top - mi.rcWork.top).abs() <= 12;
                        let size_matches = (w_width - work_width).abs() <= 12 && (w_height - work_height).abs() <= 12;
                        if pos_matches && size_matches {
                            return true;
                        }
                    }
                }
            }
            return false;
        }
    }
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}
#[cfg(not(windows))]
fn is_window_maximized_or_workarea(_hwnd: isize, ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

impl VortexApp {
    /// Center the window on the active monitor with the exact same aspect ratio as the monitor,
    /// scaled to comfortably fit without overflowing the work area in windowed mode.
    pub fn center_window_with_monitor_aspect_ratio(&mut self, ctx: &egui::Context) {
        if self.is_fullscreen {
            self.set_fullscreen(ctx, false);
        }

        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
            use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW};

            let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let hmon = unsafe { MonitorFromWindow(self.parent_hwnd as _, MONITOR_DEFAULTTONEAREST) };
            if !hmon.is_null() && unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
                let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(1) as f32;
                let mon_h = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1) as f32;
                let mon_ar = mon_w / mon_h;

                let work_w = (mi.rcWork.right - mi.rcWork.left).max(400) as f32;
                let work_h = (mi.rcWork.bottom - mi.rcWork.top).max(300) as f32;

                // Scale to 75% of work area while preserving the exact monitor aspect ratio
                let target_scale = 0.75;
                let mut win_w = (work_w * target_scale).round();
                let mut win_h = (win_w / mon_ar).round();

                if win_h > work_h * target_scale {
                    win_h = (work_h * target_scale).round();
                    win_w = (win_h * mon_ar).round();
                }

                // Clamped so it strictly never overflows the monitor work area
                win_w = win_w.min(work_w - 40.0).max(480.0);
                win_h = win_h.min(work_h - 40.0).max(320.0);

                let left = mi.rcWork.left + ((work_w - win_w) / 2.0).round() as i32;
                let top = mi.rcWork.top + ((work_h - win_h) / 2.0).round() as i32;

                let vis_flag = if self.window_revealed { SWP_SHOWWINDOW } else { SWP_NOACTIVATE };
                unsafe {
                    SetWindowPos(
                        self.parent_hwnd as _,
                        0 as _,
                        left,
                        top,
                        win_w as i32,
                        win_h as i32,
                        SWP_NOZORDER | SWP_FRAMECHANGED | vis_flag,
                    );
                }

                let ppp = ctx.pixels_per_point().max(0.1);
                let log_w = win_w / ppp;
                let log_h = win_h / ppp;
                let log_left = left as f32 / ppp;
                let log_top = top as f32 / ppp;

                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(log_w, log_h)));
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(log_left, log_top)));

                self.last_windowed_rect = Some(Rect::from_min_size(
                    Pos2::new(log_left, log_top),
                    Vec2::new(log_w, log_h),
                ));
                self.config.window_width = log_w;
                self.config.window_height = log_h;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                self.osd.show(format!("Window Centered ({:.0}×{:.0}, {:.2}:1)", win_w, win_h, mon_ar), 1500);
            }
        }
    }

    pub fn resize_window_to_preset(&mut self, ctx: &egui::Context, factor: f32, stats: &MediaStats) {
        if self.is_fullscreen {
            self.set_fullscreen(ctx, false);
        }
        let vw = if stats.video_width > 0 { stats.video_width as f32 } else { 1280.0 };
        let vh = if stats.video_height > 0 { stats.video_height as f32 } else { 720.0 };
        let video_ar = vw / vh;
        let is_docked_pl = self.show_playlist && !self.config.playlist_detached;
        let extra_w_logical = if is_docked_pl { 330.0 } else { 0.0 };
        let ppp = ctx.pixels_per_point().max(0.1);
        #[cfg_attr(not(windows), allow(unused_variables))]
        let extra_w_px = (extra_w_logical * ppp).round();
        #[cfg_attr(not(windows), allow(unused_variables))]
        let extra_h_px = 0.0;

        // Target video dimensions in physical pixels
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut target_vid_w_px = (vw * factor).round();
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut target_vid_h_px = (target_vid_w_px / video_ar).round();

        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
            use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW};

            let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let hmon = unsafe { MonitorFromWindow(self.parent_hwnd as _, MONITOR_DEFAULTTONEAREST) };
            if !hmon.is_null() && unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
                let max_w = ((mi.rcWork.right - mi.rcWork.left).max(400) - 20) as f32;
                let max_h = ((mi.rcWork.bottom - mi.rcWork.top).max(300) - 20) as f32;

                // Clamp video area so total window fits comfortably on screen
                if target_vid_w_px + extra_w_px > max_w || target_vid_h_px + extra_h_px > max_h {
                    let scale = ((max_w - extra_w_px) / target_vid_w_px).min((max_h - extra_h_px) / target_vid_h_px);
                    target_vid_w_px = (target_vid_w_px * scale).round();
                    target_vid_h_px = (target_vid_w_px / video_ar).round();
                }

                let total_pw = target_vid_w_px + extra_w_px;
                let total_ph = target_vid_h_px + extra_h_px;

                let work_w = (mi.rcWork.right - mi.rcWork.left) as f32;
                let work_h = (mi.rcWork.bottom - mi.rcWork.top) as f32;
                let left = mi.rcWork.left + ((work_w - total_pw) / 2.0).round() as i32;
                let top = mi.rcWork.top + ((work_h - total_ph) / 2.0).round() as i32;

                let vis_flag = if self.window_revealed { SWP_SHOWWINDOW } else { SWP_NOACTIVATE };
                unsafe {
                    SetWindowPos(self.parent_hwnd as _, 0 as _, left, top, total_pw as i32, total_ph as i32, SWP_NOZORDER | SWP_FRAMECHANGED | vis_flag);
                }

                let log_w = total_pw / ppp;
                let log_h = total_ph / ppp;
                let log_left = left as f32 / ppp;
                let log_top = top as f32 / ppp;

                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(log_w, log_h)));
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(log_left, log_top)));

                self.last_windowed_rect = Some(Rect::from_min_size(
                    Pos2::new(log_left, log_top),
                    Vec2::new(log_w, log_h),
                ));
                self.config.window_width = log_w;
                self.config.window_height = log_h;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
            }
        }
        #[cfg(not(windows))]
        {
            let total_w = target_vid_w_px / ppp + extra_w_logical;
            let total_h = target_vid_h_px / ppp;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(total_w, total_h)));
        }

        let pct = (factor * 100.0).round() as i32;
        self.osd.show(format!("Window Size: {}% ({:.0}×{:.0} - Zero Black Bars)", pct, target_vid_w_px, target_vid_h_px), 1500);
    }

    /// Snap window geometry to match the exact video aspect ratio, eliminating all letterbox/pillarbox bars.
    pub fn snap_window_to_video_aspect_ratio(&mut self, ctx: &egui::Context) {
        if self.is_fullscreen {
            return;
        }
        let stats = if let Ok(ref p) = self.player { p.stats() } else { return; };
        if stats.video_width == 0 || stats.video_height == 0 {
            return;
        }
        let target_ar = stats.video_width as f32 / stats.video_height as f32;
        let is_docked_pl = self.show_playlist && !self.config.playlist_detached;
        let extra_w_logical = if is_docked_pl { 330.0 } else { 0.0 };
        let ppp = ctx.pixels_per_point().max(0.1);
        #[cfg_attr(not(windows), allow(unused_variables))]
        let extra_w_px = (extra_w_logical * ppp).round();
        #[cfg_attr(not(windows), allow(unused_variables))]
        let extra_h_px = 0.0;

        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetWindowPos, SWP_NOZORDER, IsZoomed};
            use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};

            if unsafe { IsZoomed(self.parent_hwnd as _) } != 0 {
                return;
            }

            let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if unsafe { GetWindowRect(self.parent_hwnd as _, &mut wr) } != 0 {
                let cur_w = (wr.right - wr.left).max(100) as f32;

                // Keep current width and adjust height so video matches exact aspect ratio
                let mut video_w_px = (cur_w - extra_w_px).max(200.0);
                let mut video_h_px = (video_w_px / target_ar).round();
                let mut new_h_px = video_h_px + extra_h_px;
                let mut new_w_px = cur_w;

                let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                let hmon = unsafe { MonitorFromWindow(self.parent_hwnd as _, MONITOR_DEFAULTTONEAREST) };
                if !hmon.is_null() && unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
                    let max_h = ((mi.rcWork.bottom - mi.rcWork.top).max(300) - 20) as f32;
                    let max_w = ((mi.rcWork.right - mi.rcWork.left).max(400) - 20) as f32;
                    if new_h_px > max_h {
                        new_h_px = max_h;
                        video_h_px = (new_h_px - extra_h_px).max(100.0);
                        video_w_px = (video_h_px * target_ar).round();
                        new_w_px = video_w_px + extra_w_px;
                    }
                    if new_w_px > max_w {
                        new_w_px = max_w;
                        video_w_px = (new_w_px - extra_w_px).max(200.0);
                        video_h_px = (video_w_px / target_ar).round();
                        new_h_px = video_h_px + extra_h_px;
                    }
                }

                let cur_h = (wr.bottom - wr.top).max(100) as f32;
                if (cur_w - new_w_px).abs() < 2.0 && (cur_h - new_h_px).abs() < 2.0 {
                    return;
                }

                unsafe {
                    SetWindowPos(
                        self.parent_hwnd as _,
                        0 as _,
                        wr.left,
                        wr.top,
                        new_w_px as i32,
                        new_h_px as i32,
                        SWP_NOZORDER | windows_sys::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE,
                    );
                }

                let log_w = new_w_px / ppp;
                let log_h = new_h_px / ppp;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(log_w, log_h)));
                self.config.window_width = log_w;
                self.config.window_height = log_h;
                let (config_clone, config_rev) = self.config.snapshot();
                std::thread::spawn(move || {
                    let _ = config_clone.save_snapshot(config_rev);
                });
                self.osd.show(format!("Window Snapped to Aspect Ratio ({:.2}:1)", target_ar), 1500);
            }
        }
        #[cfg(not(windows))]
        {
            let log_w = (self.config.window_width - extra_w_logical).max(200.0);
            let log_h = (log_w / target_ar).round();
            let total_w = log_w + extra_w_logical;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(total_w, log_h)));
        }
    }

    /// Toggle the playlist panel, and if in docked (non-detached) mode and the window is not
    /// maximized/fullscreen, automatically expand/contract the window width by 330px so the video
    /// area is preserved at the same size — Vortex / MPC-HC style.
    pub fn toggle_playlist_unified(&mut self, ctx: &egui::Context) {
        let opening = !self.show_playlist;
        self.show_playlist = opening;

        // Only resize when docked and windowed (not fullscreen, not maximized)
        ctx.request_repaint();
    }


    pub fn toggle_maximize_window(&mut self, ctx: &egui::Context) {
        self.last_maximize_time = std::time::Instant::now();
        if self.is_fullscreen {
            self.set_fullscreen(ctx, false);
            return;
        }
        let is_max = is_window_maximized_or_workarea(self.parent_hwnd, ctx);
        if is_max {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            #[cfg(windows)]
            if self.parent_hwnd != 0 {
                use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_RESTORE};
                unsafe {
                    ShowWindow(self.parent_hwnd as _, SW_RESTORE);
                }
            }
        } else {
            #[cfg(windows)]
            if self.parent_hwnd != 0 {
                use windows_sys::Win32::Foundation::RECT;
                use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, ShowWindow, SW_MAXIMIZE};

                let mut cur_rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if unsafe { GetWindowRect(self.parent_hwnd as _, &mut cur_rc) } != 0 && (cur_rc.right - cur_rc.left) >= 200 && (cur_rc.bottom - cur_rc.top) >= 100 {
                    let ppp = ctx.pixels_per_point().max(0.1);
                    self.last_windowed_rect = Some(Rect::from_min_size(
                        Pos2::new(cur_rc.left as f32 / ppp, cur_rc.top as f32 / ppp),
                        Vec2::new((cur_rc.right - cur_rc.left) as f32 / ppp, (cur_rc.bottom - cur_rc.top) as f32 / ppp),
                    ));
                }

                unsafe {
                    ShowWindow(self.parent_hwnd as _, SW_MAXIMIZE);
                    crate::platform::apply_border_suppression(self.parent_hwnd as _);
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
        ctx.request_repaint();
    }

    pub fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        let next = !self.is_fullscreen;
        self.set_fullscreen(ctx, next);
    }

    pub fn set_fullscreen(&mut self, ctx: &egui::Context, fullscreen: bool) {
        if self.is_fullscreen != fullscreen {
            if fullscreen {
                if self.pip_mode.is_pip {
                    self.toggle_pip(ctx);
                }
                // Save current window state before entering fullscreen
                #[cfg(windows)]
                let is_max = if self.parent_hwnd != 0 {
                    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed(self.parent_hwnd as _) != 0 }
                } else {
                    is_window_maximized_or_workarea(self.parent_hwnd, ctx)
                };
                #[cfg(not(windows))]
                let is_max = is_window_maximized_or_workarea(self.parent_hwnd, ctx);

                self.pre_fullscreen_maximized = is_max;

                #[cfg(windows)]
                let mut was_workarea = false;
                #[cfg(windows)]
                if self.parent_hwnd != 0 {
                    use windows_sys::Win32::Foundation::RECT;
                    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
                    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    if unsafe { GetWindowRect(self.parent_hwnd as _, &mut rc) } != 0 {
                        let rw = rc.right - rc.left;
                        let rh = rc.bottom - rc.top;
                        let h_mon = unsafe { MonitorFromWindow(self.parent_hwnd as _, MONITOR_DEFAULTTONEAREST) };
                        let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
                        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                        let is_near_workarea = if unsafe { GetMonitorInfoW(h_mon, &mut mi) } != 0 {
                            let work_w = mi.rcWork.right - mi.rcWork.left;
                            let work_h = mi.rcWork.bottom - mi.rcWork.top;
                            (rw >= work_w - 24) && (rh >= work_h - 24)
                        } else {
                            false
                        };
                        was_workarea = is_max || is_near_workarea;
                        if rw >= 200 && rh >= 100 {
                            self.pre_fullscreen_win32_rect = Some(rc);
                            let ppp = ctx.pixels_per_point().max(0.1);
                            let r = Rect::from_min_size(
                                Pos2::new(rc.left as f32 / ppp, rc.top as f32 / ppp),
                                Vec2::new(rw as f32 / ppp, rh as f32 / ppp),
                            );
                            self.pre_fullscreen_rect = Some(r);
                            self.last_windowed_rect = Some(r);
                        }
                    }
                }
                #[cfg(windows)]
                {
                    self.pre_fullscreen_was_workarea = was_workarea;
                }
                #[cfg(not(windows))]
                {
                    self.pre_fullscreen_was_workarea = is_max;
                    if let Some(r) = ctx.input(|i| i.viewport().outer_rect.or(i.viewport().inner_rect).or(i.raw.screen_rect)) {
                        self.pre_fullscreen_rect = Some(r);
                        self.last_windowed_rect = Some(r);
                    }
                }

                self.is_fullscreen = true;
                self.is_top_hovered = false;
                self.is_bottom_hovered = false;
                self.last_fullscreen_change = std::time::Instant::now();
                self.last_mouse_activity = std::time::Instant::now() - std::time::Duration::from_secs(10);
                #[cfg(windows)]
                if self.parent_hwnd != 0 {
                    set_native_fullscreen(
                        self.parent_hwnd,
                        0,
                        true,
                        self.pre_fullscreen_was_workarea || self.pre_fullscreen_maximized,
                        self.pre_fullscreen_win32_rect,
                        self.config.always_on_top,
                    );
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                }
                #[cfg(not(windows))]
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            } else {
                // Leaving fullscreen
                self.is_fullscreen = false;
                self.is_top_hovered = false;
                self.is_bottom_hovered = false;
                self.last_fullscreen_change = std::time::Instant::now();
                self.restore_frames_pending = 0;
                #[cfg(windows)]
                let was_workarea = self.pre_fullscreen_was_workarea || self.pre_fullscreen_maximized;
                #[cfg(windows)]
                if self.parent_hwnd != 0 {
                    set_native_fullscreen(
                        self.parent_hwnd,
                        0,
                        false,
                        was_workarea,
                        self.pre_fullscreen_win32_rect,
                        self.config.always_on_top,
                    );
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                if self.pre_fullscreen_maximized {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    if let Some(target) = self.pre_fullscreen_rect.or(self.last_windowed_rect) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(target.min.into()));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target.size()));
                    }
                }
            }

            if let Ok(ref player) = self.player {
                player.set_video_align_y("center");
            }
            ctx.request_repaint();
            self.osd.show(if self.is_fullscreen { "Fullscreen".to_string() } else { "Windowed".to_string() }, 1200);
        }
    }

    pub fn toggle_pip(&mut self, ctx: &egui::Context) {
        if self.is_fullscreen {
            self.set_fullscreen(ctx, false);
        }
        self.pip_mode.is_pip = !self.pip_mode.is_pip;
        let is_pip = self.pip_mode.is_pip;
        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            set_native_pip(self.parent_hwnd, is_pip);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            if is_pip { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal }
        ));
        self.osd.show(if is_pip { "Picture-in-Picture: ON".to_string() } else { "Picture-in-Picture: OFF".to_string() }, 1200);
    }

    pub fn close_current_media(&mut self, stats: &mut MediaStats, ctx: &egui::Context) {
        if let Ok(ref player) = self.player {
            if !stats.file_path.is_empty() && stats.time_pos > 1.0 && self.pending_resume.is_none() {
                let save_pos = if stats.duration > 0.0 && stats.time_pos >= stats.duration - 8.0 { 0.0 } else { stats.time_pos };
                self.config.save_resume_time(&stats.file_path, save_pos);
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
            }
            self.prev_was_playing = false;
            self.is_loading_media = false;
            self.pending_history_record = None;
            player.close_media();
            self.bookmark_mgr.set_video(None);
            self.playlist.lock().unwrap().current_index = None;
            self.taskbar.clear_progress(self.parent_hwnd);
            self.music_view.clear();
            self.osd.show("✕ Closed Media (Home Screen)".to_string(), 1200);

            // Immediately reset local stats so current frame renders home screen & hides child video window
            stats.is_idle = true;
            stats.file_path.clear();
            stats.title.clear();
            stats.artist.clear();
            stats.album.clear();
            stats.duration = 0.0;
            stats.time_pos = 0.0;
            stats.percent_pos = 0.0;
            stats.video_width = 0;
            stats.video_height = 0;
            stats.chapters.clear();
            stats.eof_reached = false;
            self.has_handled_eof = true;
            self.pending_auto_fit_video = None;
            self.pending_resume = None;
            self.intro_segment_key = None;
            self.intro_btn_shown_at = None;
            self.intro_last_time_pos = 0.0;
            self.last_skipped_chapter_index = None;
            self.media_closed_this_frame = true;
            self.last_opened_path = None;

            ctx.request_repaint();
        }
    }

    pub fn skip_intro_or_op(&mut self, stats: &MediaStats) {
        self.intro_btn_shown_at = None;
        if let Ok(ref player) = self.player {
            // 1. If currently inside a chapter, skip forward to next non-skip chapter or end of video!
            if !stats.chapters.is_empty() {
                let current_ch_idx = stats.chapters.iter().position(|c| {
                    if let Some(next_c) = stats.chapters.iter().find(|n| n.index == c.index + 1) {
                        stats.time_pos >= c.time_pos && stats.time_pos < next_c.time_pos
                    } else {
                        stats.time_pos >= c.time_pos
                    }
                });

                if let Some(idx) = current_ch_idx {
                    let cur = &stats.chapters[idx];
                    // Look ahead for the next chapter that is NOT a skip chapter
                    let mut target_ch = None;
                    for n in stats.chapters.iter().skip(idx + 1) {
                        if !self.config.matches_skip_chapter(&n.title) {
                            target_ch = Some(n);
                            break;
                        }
                    }

                    if let Some(next_c) = target_ch {
                        player.seek_absolute(next_c.time_pos);
                        let msg = format!("Skipped to: {} ⏭", next_c.title);
                        self.osd.show(msg, 1500);
                        return;
                    } else {
                        // Current chapter is the last chapter or all subsequent are skip chapters
                        let target_pos = (stats.duration - 0.5).max(0.0);
                        if stats.time_pos < target_pos - 1.0 {
                            player.seek_absolute(target_pos);
                            let msg = format!("Skipped {}: jumped to end ⏭", cur.title);
                            self.osd.show(msg, 1500);
                            return;
                        }
                    }
                }
            }

            // 2. If configured intro duration
            if self.config.skip_intro_sec > 0.0 && stats.time_pos < self.config.skip_intro_sec {
                player.seek_absolute(self.config.skip_intro_sec);
                let msg = format!("Skipped Intro ({:.0}s) ⏭", self.config.skip_intro_sec);
                self.osd.show(msg, 1500);
                return;
            }

            // 3. Standard Anime OP duration (85s)
            player.seek_relative(85.0);
            self.osd.show("Skipped 85s (Anime OP) ⏭".to_string(), 1500);
        }
    }

    /// Single source of truth for whether the video may be cropped.
    ///
    /// Windowed mode must never crop the picture: the video is letterboxed
    /// (black bars) whenever the window's aspect ratio differs from the
    /// video's, so nothing is cut off. Only an explicit "Crop to Fill"
    /// choice by the user, or the fullscreen/maximized auto-crop option,
    /// is allowed to trim the image.
    ///
    /// Only `panscan` is managed here - `keepaspect` and the aspect override
    /// stay under the control of the aspect-ratio setting itself.
    fn apply_crop_policy(&mut self, is_max: bool) {
        let is_cinema = self.is_fullscreen || is_max;
        let key = (
            self.config.aspect_ratio.clone(),
            self.config.auto_crop_fill_black_bars,
            is_cinema,
        );
        if self.last_crop_policy == key {
            return;
        }
        let Ok(ref player) = self.player else { return };
        self.last_crop_policy = key;

        // "crop_fill" is an explicit user request to fill the window without
        // bars, so it always wins. Otherwise only fullscreen/maximized may
        // auto-crop, and windowed playback always letterboxes.
        let crop = if self.config.aspect_ratio == "crop_fill" {
            true
        } else {
            is_cinema && self.config.auto_crop_fill_black_bars
        };

        // panscan is what actually trims pixels; 0 keeps the whole frame
        // visible and lets mpv draw the black bars.
        player.set_property_double("panscan", if crop { 1.0 } else { 0.0 });
    }

    /// Render invisible 8-way resize handles along all window edges and corners & display pixel dimensions OSD (Vortex style)
    fn handle_window_resizing(&mut self, ctx: &egui::Context, stats: &MediaStats) {
        if self.restore_frames_pending > 0 {
            self.restore_frames_pending -= 1;
            if self.pre_fullscreen_maximized {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            } else if let Some(target) = self.pre_fullscreen_rect {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(target.min.into()));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target.size()));
            }
            ctx.request_repaint();
        }

        #[cfg(windows)]
        let is_max = if self.parent_hwnd != 0 {
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed(self.parent_hwnd as _) != 0 }
        } else {
            is_window_maximized_or_workarea(self.parent_hwnd, ctx)
        };
        #[cfg(not(windows))]
        let is_max = is_window_maximized_or_workarea(self.parent_hwnd, ctx);

        if let Some(ref target_path) = self.pending_auto_fit_video {
            let surface_ready = self.video_surface.lock().map(|s| s.has_rendered_any_frame).unwrap_or(true);
            let time_elapsed = self.media_load_start.elapsed().as_millis() >= 400;
            if (surface_ready || time_elapsed) && crate::engine::player::canonical_media_key(&stats.file_path) == crate::engine::player::canonical_media_key(target_path) && stats.video_width > 0 && stats.video_height > 0 && !stats.is_idle && !MusicBackgroundView::is_song(stats) {
                if !self.is_fullscreen && !is_max && self.config.auto_fit_window_to_video {
                    self.snap_window_to_video_aspect_ratio(ctx);
                }
                self.pending_auto_fit_video = None;
            }
        }

        // Keep the video letterboxed (black bars) in windowed mode and never
        // cropped; the crop policy is re-evaluated here so that switching
        // between windowed, fullscreen and maximized always lands on the
        // right behaviour.
        self.apply_crop_policy(is_max);

        #[cfg(windows)]
        {
            if stats.video_width > 0 && stats.video_height > 0 && !stats.is_idle && !MusicBackgroundView::is_song(stats) {
                let target_ar = stats.video_width as f32 / stats.video_height as f32;
                let is_docked_pl = self.show_playlist && !self.config.playlist_detached;
                let ppp = ctx.pixels_per_point().max(0.1);
                let extra_w_px = if is_docked_pl { (330.0 * ppp).round() as u32 } else { 0 };
                let extra_h_px = 0;
                crate::platform::windows::taskbar::set_active_aspect_ratio(target_ar, extra_w_px, extra_h_px);
                crate::platform::windows::taskbar::set_lock_aspect_ratio(self.config.lock_aspect_ratio);
            } else {
                crate::platform::windows::taskbar::set_active_aspect_ratio(0.0, 0, 0);
            }
        }

        if !self.is_fullscreen && !self.pip_mode.is_pip && !is_max && self.restore_frames_pending == 0 {
            #[cfg(windows)]
            let cur_rect = if self.parent_hwnd != 0 {
                use windows_sys::Win32::Foundation::RECT;
                use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                if unsafe { GetWindowRect(self.parent_hwnd as _, &mut rc) } != 0 && (rc.right - rc.left) >= 200 && (rc.bottom - rc.top) >= 100 {
                    self.pre_fullscreen_win32_rect = Some(rc);
                    let ppp = ctx.pixels_per_point();
                    Some(Rect::from_min_size(
                        Pos2::new(rc.left as f32 / ppp, rc.top as f32 / ppp),
                        Vec2::new((rc.right - rc.left) as f32 / ppp, (rc.bottom - rc.top) as f32 / ppp),
                    ))
                } else {
                    None
                }
            } else {
                None
            };
            #[cfg(not(windows))]
            let cur_rect: Option<Rect> = None;

            let cur_rect = cur_rect.or_else(|| {
                ctx.input(|i| {
                    i.viewport().outer_rect
                        .or(i.viewport().inner_rect)
                        .or(i.raw.screen_rect)
                })
            });

            if let Some(r) = cur_rect {
                if r.width() >= 200.0 && r.height() >= 100.0 {
                    self.last_windowed_rect = Some(r);
                    self.config.window_width = r.width();
                    self.config.window_height = r.height();
                }
            }
        }

        let screen = get_window_client_rect(ctx);
        let ppp = ctx.pixels_per_point();

        #[cfg(windows)]
        let (phys_w, phys_h) = if self.parent_hwnd != 0 {
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            unsafe { GetClientRect(self.parent_hwnd as _, &mut rc) };
            let w = (rc.right - rc.left).max(1) as u32;
            let h = (rc.bottom - rc.top).max(1) as u32;
            (w, h)
        } else {
            (((screen.width() * ppp).round() as u32).max(1), ((screen.height() * ppp).round() as u32).max(1))
        };
        #[cfg(not(windows))]
        let (phys_w, phys_h) = {
            (((screen.width() * ppp).round() as u32).max(1), ((screen.height() * ppp).round() as u32).max(1))
        };

        let cur_size = Vec2::new(phys_w as f32, phys_h as f32);

        if let Some(last_size) = self.last_viewport_size {
            if (cur_size.x - last_size.x).abs() >= 8.0 || (cur_size.y - last_size.y).abs() >= 8.0 {
                if !self.is_fullscreen && !is_max {
                    static LAST_RESIZE_OSD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                    #[cfg(windows)]
                    let now_ms = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
                    #[cfg(not(windows))]
                    let now_ms: u64 = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    let prev_ms = LAST_RESIZE_OSD.load(std::sync::atomic::Ordering::Relaxed);
                    if now_ms.saturating_sub(prev_ms) >= 120 {
                        LAST_RESIZE_OSD.store(now_ms, std::sync::atomic::Ordering::Relaxed);
                        self.osd.show_resize(phys_w, phys_h, stats.video_width, stats.video_height);
                    }
                }
                self.last_viewport_size = Some(cur_size);
            }
        } else {
            self.last_viewport_size = Some(cur_size);
        }

        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            // Windows native WM_NCHITTEST in taskbar.rs handles all borders and corners natively with 0 latency
            return;
        }

        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if is_max {
            return;
        }

        let egui_size = ctx.input(|i| {
            i.viewport().inner_rect
                .or(i.raw.screen_rect)
                .map(|r| r.size())
        });
        let width = if let Some(sz) = egui_size { screen.width().min(sz.x) } else { screen.width() };
        let height = if let Some(sz) = egui_size { screen.height().min(sz.y) } else { screen.height() };

        let border_size = 6.0;
        let border_size_top = 3.0; // Minimal 3px top sliver on Linux so titlebar dragging and buttons are never blocked
        let corner_size = 10.0;
        let corner_size_top = 4.0;

        use egui::viewport::ResizeDirection;

        let handles: &[(Rect, ResizeDirection, egui::CursorIcon)] = &[
            // 4 Corners
            (Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(corner_size, corner_size_top)), ResizeDirection::NorthWest, egui::CursorIcon::ResizeNorthWest),
            (Rect::from_min_size(Pos2::new(width - corner_size, 0.0), Vec2::new(corner_size, corner_size_top)), ResizeDirection::NorthEast, egui::CursorIcon::ResizeNorthEast),
            (Rect::from_min_size(Pos2::new(0.0, height - corner_size), Vec2::new(corner_size, corner_size)), ResizeDirection::SouthWest, egui::CursorIcon::ResizeSouthWest),
            (Rect::from_min_size(Pos2::new(width - corner_size, height - corner_size), Vec2::new(corner_size, corner_size)), ResizeDirection::SouthEast, egui::CursorIcon::ResizeSouthEast),
            // 4 Edges
            (Rect::from_min_size(Pos2::new(corner_size, 0.0), Vec2::new(width - 2.0 * corner_size, border_size_top)), ResizeDirection::North, egui::CursorIcon::ResizeNorth),
            (Rect::from_min_size(Pos2::new(corner_size, height - border_size), Vec2::new(width - 2.0 * corner_size, border_size)), ResizeDirection::South, egui::CursorIcon::ResizeSouth),
            (Rect::from_min_size(Pos2::new(0.0, corner_size_top), Vec2::new(border_size, height - corner_size_top - corner_size)), ResizeDirection::West, egui::CursorIcon::ResizeWest),
            (Rect::from_min_size(Pos2::new(width - border_size, corner_size_top), Vec2::new(border_size, height - corner_size_top - corner_size)), ResizeDirection::East, egui::CursorIcon::ResizeEast),
        ];

        if let Some(pos) = ctx.pointer_hover_pos().or_else(|| ctx.pointer_latest_pos()) {
            for (rect, dir, cursor) in handles {
                if rect.contains(pos) {
                    ctx.set_cursor_icon(*cursor);
                    if ctx.input(|inp| inp.pointer.button_pressed(egui::PointerButton::Primary)) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(*dir));
                    }
                    break;
                }
            }
        }
    }

    pub fn handle_ipc_commands(&mut self, ctx: &egui::Context, file_to_open: &mut Option<PathBuf>, stats: &MediaStats) {
        while let Some(cmd) = self.ipc_server.poll_command() {
            match cmd {
                crate::engine::IpcCommand::Play => {
                    if let Ok(ref p) = self.player {
                        p.play();
                        self.osd.show("▶ Play".to_string(), 1200);
                    }
                }
                crate::engine::IpcCommand::Pause => {
                    if let Ok(ref p) = self.player {
                        p.pause();
                        self.osd.show("⏸ Pause".to_string(), 1200);
                    }
                }
                crate::engine::IpcCommand::TogglePause => {
                    if let Ok(ref p) = self.player {
                        p.toggle_pause();
                        self.osd.show_play_pause(!stats.is_paused);
                    }
                }
                crate::engine::IpcCommand::Stop => {
                    if let Ok(ref p) = self.player {
                        p.stop();
                        self.osd.show("⏹ Stop".to_string(), 1200);
                    }
                }
                crate::engine::IpcCommand::SeekRelative(offset) => {
                    if let Ok(ref p) = self.player {
                        p.seek_relative(offset);
                        self.osd.show_seek(stats.time_pos + offset, stats.duration, Some(offset));
                    }
                }
                crate::engine::IpcCommand::SeekAbsolute(pos) => {
                    if let Ok(ref p) = self.player {
                        p.seek_absolute(pos);
                        self.osd.show_seek(pos, stats.duration, None);
                    }
                }
                crate::engine::IpcCommand::SeekPercent(pct) => {
                    if let Ok(ref p) = self.player {
                        p.seek_percent(pct);
                        let dur = stats.duration;
                        let target_time = dur * (pct / 100.0);
                        self.osd.show_seek(target_time, dur, None);
                    }
                }
                crate::engine::IpcCommand::SetVolume(vol) => {
                    if let Ok(ref p) = self.player {
                        let clamped = vol.clamp(0.0, self.config.volume_boost_limit);
                        p.set_volume(clamped);
                        self.config.volume = clamped;
                        self.osd.show_volume(clamped, false);
                    }
                }
                crate::engine::IpcCommand::ToggleMute => {
                    if let Ok(ref p) = self.player {
                        p.toggle_mute();
                        self.osd.show_volume(stats.volume, !stats.is_muted);
                    }
                }
                crate::engine::IpcCommand::ToggleFullscreen => {
                    self.toggle_fullscreen(ctx);
                }
                crate::engine::IpcCommand::SetSpeed(speed) => {
                    if let Ok(ref p) = self.player {
                        let clamped = speed.clamp(0.1, 4.0);
                        p.set_speed(clamped);
                        self.osd.show(format!("Speed: {:.2}x", clamped), 1200);
                    }
                }
                crate::engine::IpcCommand::OpenFile(path_str) => {
                    self.restore_and_focus(&ctx);
                    let pb = PathBuf::from(path_str);
                    self.playlist.lock().unwrap().clear();
                    *file_to_open = Some(pb);
                }
                crate::engine::IpcCommand::EnqueueFile(path_str) => {
                    self.restore_and_focus(&ctx);
                    let pb = PathBuf::from(&path_str);
                    let display_name = pb.file_name().and_then(|n| n.to_str()).unwrap_or(&path_str).to_string();
                    let was_empty = {
                        let mut pl = self.playlist.lock().unwrap();
                        let empty_before = pl.items.is_empty();
                        pl.add_item(pb.clone());
                        empty_before
                    };
                    if stats.is_idle && stats.file_path.is_empty() && was_empty {
                        *file_to_open = Some(pb);
                    } else {
                        self.osd.show(format!("➕ Enqueued: {}", display_name), 1600);
                        self.save_current_playback_state();
                    }
                }
                crate::engine::IpcCommand::FocusWindow => {
                    self.restore_and_focus(&ctx);
                }
                crate::engine::IpcCommand::OpenUrl(url_str) => {
                    if let Ok(ref p) = self.player {
                        self.is_loading_media = true;
                        self.media_load_start = std::time::Instant::now();
                        self.has_handled_eof = false;
                        self.last_saved_time_pos = 0.0;
                        self.pending_resume = None;
                        self.pending_history_record = None;
                        self.last_opened_path = Some(PathBuf::from(&url_str));
                        self.last_opened_time = std::time::Instant::now();
                        p.load_file(&url_str);
                        p.play();
                        self.toast.info(format!("Stream: {}", url_str));
                    }
                }
                crate::engine::IpcCommand::NextTrack => {
                    if let Some(next_p) = self.playlist.lock().unwrap().next() {
                        *file_to_open = Some(next_p);
                    }
                }
                crate::engine::IpcCommand::PrevTrack => {
                    if let Some(prev_p) = self.playlist.lock().unwrap().previous() {
                        *file_to_open = Some(prev_p);
                    }
                }
                crate::engine::IpcCommand::CycleAudio => {
                    if let Ok(ref p) = self.player {
                        p.cycle_audio_track();
                        self.osd.show("Audio Track Cycled".to_string(), 1200);
                    }
                }
                crate::engine::IpcCommand::CycleSubtitle => {
                    if let Ok(ref p) = self.player {
                        p.cycle_subtitle_track();
                        self.osd.show("Subtitle Track Cycled".to_string(), 1200);
                    }
                }
                crate::engine::IpcCommand::TakeScreenshot => {
                    if let Ok(ref p) = self.player {
                        let pic_dir = dirs::picture_dir().unwrap_or_else(|| PathBuf::from("."));
                        let filename = format!("Vortex_{}.png", chrono::Local::now().format("%Y%m%d_%H%M%S"));
                        let out_path = pic_dir.join(filename);
                        p.take_screenshot(&out_path);
                        self.toast.success("Snapshot saved");
                    }
                }
                crate::engine::IpcCommand::StartRecording(path_str) => {
                    if let Ok(ref p) = self.player {
                        p.start_stream_recording(&path_str);
                        self.osd.show("🔴 Recording Started".to_string(), 1500);
                    }
                }
                crate::engine::IpcCommand::StopRecording => {
                    if let Ok(ref p) = self.player {
                        p.stop_stream_recording();
                        self.toast.info("Recording saved");
                    }
                }
                crate::engine::IpcCommand::MarkIntroStart => {
                    self.jasp.marked_intro_start = Some(stats.time_pos);
                    self.osd.show(format!("⏱ Intro Start Marked: {:.1}s", stats.time_pos), 1500);
                }
                crate::engine::IpcCommand::MarkIntroEnd => {
                    self.jasp.marked_intro_end = Some(stats.time_pos);
                    self.osd.show(format!("⏱ Intro End Marked: {:.1}s", stats.time_pos), 1500);
                }
                crate::engine::IpcCommand::SubmitIntroDb => {
                    if let (Some(s_sec), Some(e_sec)) = (self.jasp.marked_intro_start, self.jasp.marked_intro_end) {
                        let key = self.config.jasp_introdb_key.clone();
                        let parsed = self.jasp.parsed.lock().map(|g| g.clone()).unwrap_or_default();
                        if let Some(imdb) = parsed.imdb_id {
                            let s = parsed.season.unwrap_or(1);
                            let e = parsed.episode.unwrap_or(1);
                            std::thread::spawn(move || {
                                let _ = crate::jasp::skip::submit_introdb(&key, &imdb, s, e, s_sec, e_sec);
                            });
                            self.toast.success("Submitting intro to IntroDB...");
                        } else {
                            self.toast.error_toast("IMDB ID not resolved for IntroDB submit");
                        }
                    } else {
                        self.toast.error_toast("Mark both Intro Start and End first");
                    }
                }
                crate::engine::IpcCommand::SkipActiveSegment => {
                    let target = self.jasp.skip_segments.lock().ok().and_then(|segs| {
                        segs.iter()
                            .find(|s| stats.time_pos >= s.start_sec && stats.time_pos < s.end_sec - 0.5)
                            .map(|s| (s.end_sec, s.kind.label()))
                    });
                    if let Some((end_sec, label)) = target {
                        if let Ok(ref p) = self.player {
                            p.seek_absolute(end_sec);
                            self.osd.show(format!("⏭ {}", label), 1200);
                        }
                    }
                }
            }
        }

        if self.frame_counter % 10 == 0 && self.player.is_ok() {
            let audio_name = stats.audio_tracks.iter().find(|t| t.is_selected).map(|t| if t.title.is_empty() { format!("Track {}", t.id) } else { t.title.clone() }).unwrap_or_else(|| "Default".to_string());
            let sub_name = stats.subtitle_tracks.iter().find(|t| t.is_selected).map(|t| if t.title.is_empty() { format!("Track {}", t.id) } else { t.title.clone() }).unwrap_or_else(|| "Off".to_string());
            crate::engine::web_remote::update_shared_status(crate::engine::web_remote::WebPlayerStatus {
                status: "ok".to_string(),
                title: if stats.title.is_empty() { "VertexPlayer Ready".to_string() } else { stats.title.clone() },
                duration: stats.duration,
                time_pos: stats.time_pos,
                percent_pos: stats.percent_pos,
                is_paused: stats.is_paused,
                volume: stats.volume,
                is_muted: stats.is_muted,
                speed: stats.speed,
                audio_track: audio_name,
                subtitle_track: sub_name,
            });
            let is_song = MusicBackgroundView::is_song(&stats);
            let media_title = if !stats.title.is_empty() {
                stats.title.clone()
            } else {
                std::path::Path::new(&stats.file_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string()
            };
            self.discord_rpc.update(crate::engine::DiscordPlaybackSnapshot {
                enabled: self.config.discord_rpc_enabled,
                privacy_mode: self.config.discord_privacy_mode.clone(),
                title: media_title,
                is_playing: !stats.is_paused && !stats.is_idle,
                is_idle: stats.is_idle || stats.file_path.is_empty(),
                time_pos: stats.time_pos,
                duration: stats.duration,
                media_kind: if is_song { "Music".to_string() } else { "Video".to_string() },
            });
        }
    }
}

impl eframe::App for VortexApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if let Ok(ref player) = self.player {
            let stats = player.stats();
            let is_song = MusicBackgroundView::is_song(&stats);
            if !stats.is_idle && !stats.file_path.is_empty() && !is_song {
                return [0.0, 0.0, 0.0, 1.0];
            }
        }
        [18.0 / 255.0, 19.0 / 255.0, 24.0 / 255.0, 1.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        static FRAME_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let f_cnt = FRAME_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if f_cnt < 5 {
            crate::log_step(&format!("VortexApp::ui frame {} entered", f_cnt + 1));
        }
        let ctx = ui.ctx().clone();

        // Setup single window handles and SMTC on initial render
        if !self.attached_hwnd {
            crate::log_step("10a. !self.attached_hwnd entered");
            if let Ok(ref player) = self.player {
                crate::log_step("10b. player is Ok");
                // The mpv OpenGL render context is deliberately NOT created
                // here: creating it inside an egui pass leaves the GL state in
                // a way that breaks eframe's painting of every other viewport.
                // The app's native windows (detached playlist, media info)
                // then came up blank white and the player window went black.
                // The paint callback creates it instead, where it belongs.
                let _ = player;
                if let Ok(handle) = frame.window_handle() {
                    crate::log_step("10c. got window_handle");
                    match handle.as_raw() {
                        RawWindowHandle::Win32(win32_handle) => {
                            let parent_hwnd = win32_handle.hwnd.get();
                            crate::log_step(&format!("10d. parent_hwnd = {}", parent_hwnd));
                            self.parent_hwnd = parent_hwnd;
                            self.child_hwnd = 0;
                            #[cfg(windows)]
                            PARENT_HWND.store(parent_hwnd, std::sync::atomic::Ordering::Relaxed);
                            enable_native_borderless_resizing(parent_hwnd);
                            crate::log_step("10e. enable_native_borderless_resizing done");

                            self.smtc.init(parent_hwnd);
                            crate::log_step("10h. smtc.init done");
                            crate::platform::init_tray(parent_hwnd, self.config.system_tray_enabled);
                            self.last_tray_enabled = self.config.system_tray_enabled;
                            self.attached_hwnd = true;
                            if !self.has_initial_centered && !self.is_fullscreen {
                                self.center_window_with_monitor_aspect_ratio(&ctx);
                                self.has_initial_centered = true;
                            }
                        }
                        RawWindowHandle::Xlib(xlib_handle) => {
                            let parent_wid = xlib_handle.window as isize;
                            self.parent_hwnd = parent_wid;
                            self.child_hwnd = 0;
                            self.attached_hwnd = true;
                        }
                        RawWindowHandle::Xcb(xcb_handle) => {
                            let parent_wid = xcb_handle.window.get() as isize;
                            self.parent_hwnd = parent_wid;
                            self.child_hwnd = 0;
                            self.attached_hwnd = true;
                        }
                        RawWindowHandle::Wayland(wayland_handle) => {
                            let wid = wayland_handle.surface.as_ptr() as isize;
                            self.parent_hwnd = wid;
                            self.child_hwnd = 0;
                            self.attached_hwnd = true;
                        }
                        RawWindowHandle::AppKit(appkit_handle) => {
                            let wid = appkit_handle.ns_view.as_ptr() as isize;
                            self.parent_hwnd = wid;
                            self.child_hwnd = 0;
                            self.attached_hwnd = true;
                        }
                        _ => {}
                    }
                }
            }
        }

        if self.prev_always_on_top != self.config.always_on_top {
            self.prev_always_on_top = self.config.always_on_top;
            #[cfg(windows)]
            if self.parent_hwnd != 0 {
                set_native_always_on_top(self.parent_hwnd, self.config.always_on_top);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                if self.config.always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal }
            ));
        }

        if self.last_tray_enabled != self.config.system_tray_enabled {
            self.last_tray_enabled = self.config.system_tray_enabled;
            crate::platform::set_tray_enabled(self.parent_hwnd, self.config.system_tray_enabled);
        }

        let mut tray_file_to_open: Option<PathBuf> = None;
        for tray_cmd in crate::platform::poll_tray_commands() {
            match tray_cmd {
                crate::platform::TrayCommand::ShowWindow => {
                    self.restore_and_focus(&ctx);
                }
                crate::platform::TrayCommand::ToggleShowHide => {
                    if crate::platform::is_hidden_in_tray() {
                        self.restore_and_focus(&ctx);
                    } else {
                        #[cfg(windows)]
                        if self.parent_hwnd != 0 {
                            crate::platform::hide_window_to_tray(self.parent_hwnd);
                        }
                        #[cfg(not(windows))]
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                }
                crate::platform::TrayCommand::PlayPause => {
                    if let Ok(ref p) = self.player {
                        p.toggle_pause();
                    }
                }
                crate::platform::TrayCommand::NextTrack => {
                    if let Some(next_p) = self.playlist.lock().unwrap().next() {
                        tray_file_to_open = Some(next_p);
                    }
                }
                crate::platform::TrayCommand::PrevTrack => {
                    if let Some(prev_p) = self.playlist.lock().unwrap().previous() {
                        tray_file_to_open = Some(prev_p);
                    }
                }
                crate::platform::TrayCommand::ToggleMute => {
                    if let Ok(ref p) = self.player {
                        p.toggle_mute();
                    }
                }
                crate::platform::TrayCommand::OpenPreferences => {
                    self.restore_and_focus(&ctx);
                    self.show_preferences = true;
                }
                crate::platform::TrayCommand::Quit => {
                    self.allow_close_to_exit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.config.system_tray_enabled
                && self.config.minimize_to_tray_on_close
                && !self.allow_close_to_exit
                && self.parent_hwnd != 0
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                crate::platform::hide_window_to_tray(self.parent_hwnd);
            } else {
                self.save_current_playback_state();
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
            }
        }

        self.frame_counter = self.frame_counter.wrapping_add(1);
        if !self.window_revealed {
            if self.frame_counter < 2 {
                // Request a second frame so the window is revealed only after frame 1
                // (titlebar, canvas, and control bar) has finished rendering and swapping.
                ctx.request_repaint();
            } else {
                if self.parent_hwnd == 0 {
                    if let Ok(handle) = frame.window_handle() {
                        if let RawWindowHandle::Win32(win32_handle) = handle.as_raw() {
                            self.parent_hwnd = win32_handle.hwnd.get();
                            enable_native_borderless_resizing(self.parent_hwnd);
                        }
                    }
                }
                #[cfg(windows)]
                if self.parent_hwnd != 0 {
                    unsafe {
                        use windows_sys::Win32::Foundation::HWND;
                        use windows_sys::Win32::UI::WindowsAndMessaging::{SetForegroundWindow, ShowWindow, SW_SHOW};
                        let hwnd = self.parent_hwnd as HWND;
                        ShowWindow(hwnd, SW_SHOW);
                        SetForegroundWindow(hwnd);
                    }
                    self.taskbar.init_thumbbar(self.parent_hwnd);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.window_revealed = true;
                crate::log_step("trace: window revealed after initial full frame painted");
            }
        }
        self.active_popup_rects.clear();
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("all_active_submenu_rects"), Vec::<Rect>::new()));

        // Single frame stats already computed above

        let mut file_to_open: Option<PathBuf> = self
            .pending_initial_file
            .take()
            .or(tray_file_to_open)
            .or_else(|| self.check_auto_advance(&ctx));

        // Process completed asynchronous background folder scanning
        if let Some(ref rx) = self.folder_scan_receiver {
            ctx.request_repaint();
            match rx.try_recv() {
                Ok(media_files) => {
                    if !media_files.is_empty() {
                        let count = media_files.len();
                        let first = media_files[0].clone();
                        {
                            let mut pl = self.playlist.lock().unwrap();
                            pl.clear();
                            pl.add_items(media_files);
                            pl.current_index = Some(0);
                            self.config.last_playlist = pl.items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
                            self.config.last_playlist_index = Some(0);
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                        }
                        file_to_open = Some(first);
                        let msg = format!("Loaded {} files from folder", count);
                        self.osd.show(msg, 2500);
                    } else {
                        self.osd.show("No supported media files found in folder".to_string(), 2500);
                    }
                    self.folder_scan_receiver = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.folder_scan_receiver = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }

        // Process completed asynchronous background neighboring episodes scanning
        if let Some(ref rx) = self.neighbor_scan_receiver {
            ctx.request_repaint();
            match rx.try_recv() {
                Ok(media_files) => {
                    if !media_files.is_empty() {
                        let mut pl = self.playlist.lock().unwrap();
                        let current_path = pl.current_item().map(|it| it.path.clone())
                            .or_else(|| self.config.last_played_file.as_ref().map(PathBuf::from));
                        for f in media_files {
                            if !pl.items.iter().any(|i| i.path == f) {
                                pl.items.push(crate::playlist::PlaylistItem::from_path(f));
                            }
                        }
                        pl.sort_natural();
                        if let Some(ref cp) = current_path {
                            pl.current_index = pl.items.iter().position(|i| &i.path == cp);
                        }
                        self.config.last_playlist = pl.items.iter().map(|i| i.path.to_string_lossy().to_string()).collect();
                        self.config.last_playlist_index = pl.current_index;
                        let config_clone = self.config.clone();
                        std::thread::spawn(move || {
                            let _ = config_clone.save();
                        });
                    }
                    self.neighbor_scan_receiver = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.neighbor_scan_receiver = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }

        let mut stats = match self.player {
            Ok(ref p) => p.stats(),
            Err(_) => MediaStats::default(),
        };

        // ── Frame Drop Detection & Diagnostics Forensics Logger ───────────────
        if !stats.file_path.is_empty() && !stats.is_paused {
            let current_drops = stats.dropped_frames;
            if current_drops > self.last_logged_dropped_frames {
                let delta = current_drops - self.last_logged_dropped_frames;
                self.last_logged_dropped_frames = current_drops;
                let drop_rate = if stats.total_frames_estimated > 0 {
                    (current_drops as f64 / stats.total_frames_estimated as f64) * 100.0
                } else {
                    0.0
                };
                let is_hw = !stats.hwdec_current.is_empty() && stats.hwdec_current != "no";
                let log_msg = format!(
                    "[FRAME DROP DETECTED] +{} dropped! Total: {} (VO presentation: {}, Decoder pipeline: {}, Mistimed: {}). TimePos: {:.3}s, A/V Drift: {:+.2}ms, DropRate: {:.2}%, HW: {}, Codec: {}, Res: {}x{} @ {:.2}fps",
                    delta,
                    current_drops,
                    stats.vo_drop_frame_count,
                    stats.decoder_frame_drop_count,
                    stats.mistimed_frame_count,
                    stats.time_pos,
                    stats.avsync_drift * 1000.0,
                    drop_rate,
                    if is_hw { "Active (HW)" } else { "Inactive (SW)" },
                    stats.video_codec,
                    stats.video_width,
                    stats.video_height,
                    stats.video_fps
                );
                crate::log_playback_debug(&log_msg);
                let time_str = chrono::Local::now().format("%H:%M:%S%.3f").to_string();
                self.debug_log_entries.push_back(format!("[{}] {}", time_str, log_msg));
                if self.debug_log_entries.len() > 600 {
                    self.debug_log_entries.pop_front();
                }
            } else if current_drops < self.last_logged_dropped_frames {
                // Media changed or seek reset
                self.last_logged_dropped_frames = current_drops;
            }

            // Periodic heartbeat diagnostic metric (every 8 seconds during active playback)
            if self.last_heartbeat_log_time.elapsed() >= std::time::Duration::from_secs(8) {
                self.last_heartbeat_log_time = std::time::Instant::now();
                let is_hw = !stats.hwdec_current.is_empty() && stats.hwdec_current != "no";
                let metric_msg = format!(
                    "[PLAYBACK METRIC] Drops: {} (VO: {}, Dec: {}, Mist: {}), Time: {:.1}s/{:.1}s, A/V: {:+.2}ms, HW: {}, Res: {}x{} @ {:.2}fps, V-Bitrate: {} kbps",
                    stats.dropped_frames,
                    stats.vo_drop_frame_count,
                    stats.decoder_frame_drop_count,
                    stats.mistimed_frame_count,
                    stats.time_pos,
                    stats.duration,
                    stats.avsync_drift * 1000.0,
                    if is_hw { "HW" } else { "SW" },
                    stats.video_width,
                    stats.video_height,
                    stats.video_fps,
                    stats.video_bitrate
                );
                crate::log_playback_debug(&metric_msg);
                let time_str = chrono::Local::now().format("%H:%M:%S%.3f").to_string();
                self.debug_log_entries.push_back(format!("[{}] {}", time_str, metric_msg));
                if self.debug_log_entries.len() > 600 {
                    self.debug_log_entries.pop_front();
                }
            }
        }

        self.handle_ipc_commands(&ctx, &mut file_to_open, &stats);

        // Process OS-wide Global System Hotkeys (Background Multimedia Keys)
        for hk_evt in self.global_hotkeys.poll_events() {
            if let Ok(ref player) = self.player {
                match hk_evt {
                    crate::platform::GlobalHotkeyEvent::PlayPause => {
                        player.toggle_pause();
                        self.osd.show_play_pause(!stats.is_paused);
                    }
                    crate::platform::GlobalHotkeyEvent::Next => {
                        if let Some(next_f) = self.playlist.lock().unwrap().next() {
                            file_to_open = Some(next_f);
                            self.osd.show("Next Track".to_string(), 1200);
                        }
                    }
                    crate::platform::GlobalHotkeyEvent::Previous => {
                        if let Some(prev_f) = self.playlist.lock().unwrap().previous() {
                            file_to_open = Some(prev_f);
                            self.osd.show("Previous Track".to_string(), 1200);
                        }
                    }
                    crate::platform::GlobalHotkeyEvent::Stop => {
                        player.stop();
                        self.osd.show("Stopped".to_string(), 1200);
                    }
                    crate::platform::GlobalHotkeyEvent::VolumeUp => {
                        let cur_vol = stats.volume;
                        let next_vol = (cur_vol + 5.0).clamp(0.0, self.config.volume_boost_limit);
                        player.set_volume(next_vol);
                        self.config.volume = next_vol;
                        self.osd.show_volume(next_vol, false);
                    }
                    crate::platform::GlobalHotkeyEvent::VolumeDown => {
                        let cur_vol = stats.volume;
                        let next_vol = (cur_vol - 5.0).clamp(0.0, self.config.volume_boost_limit);
                        player.set_volume(next_vol);
                        self.config.volume = next_vol;
                        self.osd.show_volume(next_vol, false);
                    }
                    crate::platform::GlobalHotkeyEvent::Mute => {
                        player.toggle_mute();
                        self.osd.show_volume(stats.volume, !stats.is_muted);
                    }
                    crate::platform::GlobalHotkeyEvent::BringToFront => {
                        #[cfg(windows)]
                        if self.parent_hwnd != 0 {
                            unsafe {
                                windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(self.parent_hwnd as _, windows_sys::Win32::UI::WindowsAndMessaging::SW_RESTORE);
                                windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(self.parent_hwnd as _);
                            }
                        }
                    }
                }
            }
        }

        // Process seekbar hover preview frame textures, shortcuts, drag-and-drop, window resizing, A-B loop
        self.seek_preview.pump(&ctx);
        self.handle_shortcuts(&ctx, &mut stats);
        if self.media_closed_this_frame {
            file_to_open = None;
            self.media_closed_this_frame = false;
        }
        self.handle_drag_and_drop(&ctx);
        self.handle_window_resizing(&ctx, &stats);
        self.persist_track_selection_if_changed(&stats);
        self.check_load_errors();
        self.check_ab_loop_and_resume();
        self.bookmark_mgr.poll_async_load();

        // ── Windows Taskbar Navigation Hover Thumbnail Controls (7 Buttons) ──
        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            if !self.taskbar.is_thumbbar_initialized() {
                self.taskbar.init_thumbbar(self.parent_hwnd);
            }
            let thumb_cmds = self.taskbar.poll_commands();
            for cmd in thumb_cmds {
                match cmd {
                    crate::platform::windows::taskbar::THUMB_CMD_PREV => {
                        if let Some(prev) = self.playlist.lock().unwrap().previous() {
                            file_to_open = Some(prev);
                        } else if let Ok(ref player) = self.player {
                            player.prev_chapter();
                            self.osd.show("⏮ Previous Track / Chapter".to_string(), 1200);
                        }
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_REWIND => {
                        if let Ok(ref player) = self.player {
                            player.seek_relative(-10.0);
                            self.osd.show("⏪ Rewind 10s".to_string(), 1000);
                        }
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_STOP => {
                        self.close_current_media(&mut stats, &ctx);
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_PLAY_PAUSE => {
                        if stats.is_idle {
                            if let Some(target) = self.get_idle_play_target() {
                                file_to_open = Some(target);
                            }
                        } else if let Ok(ref player) = self.player {
                            player.toggle_pause();
                            self.osd.show_play_pause(!stats.is_paused);
                        }
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_FORWARD => {
                        if let Ok(ref player) = self.player {
                            player.seek_relative(10.0);
                            self.osd.show("⏩ Forward 10s".to_string(), 1000);
                        }
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_NEXT => {
                        if let Some(next) = self.playlist.lock().unwrap().next() {
                            file_to_open = Some(next);
                        } else if let Ok(ref player) = self.player {
                            player.next_chapter();
                            self.osd.show("⏭ Next Track / Chapter".to_string(), 1200);
                        }
                    }
                    crate::platform::windows::taskbar::THUMB_CMD_FULLSCREEN => {
                        self.toggle_fullscreen(&ctx);
                    }
                    _ => {}
                }
            }
        }

        let mut folder_to_open: Option<PathBuf> = None;
        let mut toggle_pip_requested = false;

        // Codec and audio/video badge string
        let is_song_mode = MusicBackgroundView::is_song(&stats);
        let _resolution_tag = if is_song_mode {
            let raw_codec = if !stats.audio_codec.is_empty() {
                stats.audio_codec.split(|c: char| c.is_whitespace() || c == '(' || c == '/').next().unwrap_or("FLAC")
            } else {
                std::path::Path::new(&stats.file_path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("AUDIO")
            };
            Some(raw_codec.to_uppercase())
        } else if stats.video_width > 0 {
            let hdr_part = if stats.is_hdr { format!(" · {}", stats.hdr_format) } else { "".to_string() };
            let bit_depth_part = if stats.pixel_format.contains("10") || stats.pixel_format.contains("p010") {
                " 10-bit"
            } else if stats.pixel_format.contains("12") {
                " 12-bit"
            } else {
                ""
            };
            Some(format!("{}x{} {}{}{}", stats.video_width, stats.video_height, stats.video_codec.to_uppercase(), bit_depth_part, hdr_part))
        } else {
            None
        };

        let sr = get_window_client_rect(&ctx);
        let screen_w = sr.width();
        let screen_h = sr.height();
        #[cfg(windows)]
        let mouse_pos = {
            let egui_pos = ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));
            if self.parent_hwnd != 0 {
                use windows_sys::Win32::Foundation::POINT;
                use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
                use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GetCursorPos, GetForegroundWindow, GetWindowThreadProcessId, GA_ROOT};
                let fg = unsafe { GetForegroundWindow() };
                let mut fg_pid = 0;
                if !fg.is_null() {
                    unsafe { GetWindowThreadProcessId(fg, &mut fg_pid) };
                }
                let is_fg = fg == (self.parent_hwnd as _)
                    || (self.child_hwnd != 0 && fg == (self.child_hwnd as _))
                    || (!fg.is_null() && unsafe { GetAncestor(fg, GA_ROOT) } == (self.parent_hwnd as _))
                    || (fg_pid != 0 && fg_pid == std::process::id());

                let mut pt = POINT { x: 0, y: 0 };
                if (self.is_fullscreen || is_fg) && unsafe { GetCursorPos(&mut pt) != 0 && ScreenToClient(self.parent_hwnd as _, &mut pt) != 0 } {
                    let ppp = ctx.pixels_per_point().max(0.1);
                    let client_pt = Pos2::new(pt.x as f32 / ppp, pt.y as f32 / ppp);
                    if client_pt.x >= -5.0 && client_pt.x <= screen_w + 5.0 && client_pt.y >= -5.0 && client_pt.y <= screen_h + 5.0 {
                        Some(client_pt)
                    } else {
                        None
                    }
                } else {
                    egui_pos
                }
            } else {
                egui_pos
            }
        };
        #[cfg(not(windows))]
        let mouse_pos = ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()));

        let mouse_moved = match (mouse_pos, self.last_mouse_pos) {
            (Some(p1), Some(p2)) => (p1 - p2).length() > 1.0,
            (Some(_), None) => true,
            _ => false,
        };
        if mouse_moved {
            if self.last_fullscreen_change.elapsed().as_millis() > 600 {
                self.last_mouse_activity = std::time::Instant::now();
            }
            self.last_mouse_pos = mouse_pos;
            ctx.request_repaint();
        }

        let is_fullscreen_active = self.is_fullscreen;
        let is_song_playback = MusicBackgroundView::is_song(&stats);
        let bar_h = if is_song_playback {
            ControlBar::HEIGHT_MUSIC
        } else if is_fullscreen_active {
            ControlBar::HEIGHT_FULLSCREEN
        } else {
            ControlBar::HEIGHT_COMPACT
        };

        let (show_top_menu, show_bottom_menu) = if self.pip_mode.is_pip {
            (false, false)
        } else if !is_fullscreen_active {
            self.is_top_hovered = false;
            self.is_bottom_hovered = false;
            (true, true)
        } else {
            let pointer_down = {
                let egui_down = ctx.input(|i| i.pointer.any_down());
                #[cfg(windows)]
                {
                    if egui_down {
                        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON, VK_MBUTTON};
                        unsafe {
                            (GetAsyncKeyState(VK_LBUTTON as i32) as i16) < 0
                                || (GetAsyncKeyState(VK_RBUTTON as i32) as i16) < 0
                                || (GetAsyncKeyState(VK_MBUTTON as i32) as i16) < 0
                        }
                    } else {
                        false
                    }
                }
                #[cfg(not(windows))]
                egui_down
            };
            let popups_open = self.show_speed_popup || self.show_audio_channels_popup;

            // Top titlebar: 32px height.
            // Hysteresis: trigger when within 38px of top; stay open while within 48px
            let top_threshold = if self.is_top_hovered { 48.0 } else { 38.0 };
            let in_top_hover = mouse_pos.map_or(false, |p| p.y <= top_threshold);

            // Bottom control bar: 52px (or 120px in music mode).
            // Hysteresis: trigger when within bar_h + 10px of bottom; stay open while within bar_h + 20px
            let bottom_threshold = if self.is_bottom_hovered { 
                screen_h - (bar_h + 20.0) 
            } else { 
                screen_h - (bar_h + 10.0) 
            };
            let in_bottom_hover = mouse_pos.map_or(false, |p| p.y >= bottom_threshold);

            // Idle timer for hiding cursor over video canvas
            let idle_secs = self.last_mouse_activity.elapsed().as_secs_f32();
            let is_idle = idle_secs > 2.5;

            // Top bar shows when hovered near top, titlebar menu button is open, or dragging
            // Does NOT show when opening the right-click context menu in fullscreen!
            let show_top = (self.show_main_menu && self.menu_anchor_pos.is_some()) 
                || in_top_hover
                || (pointer_down && self.is_top_hovered);

            // Bottom bar shows when hovered near bottom, popups open, or dragging
            // Hides IMMEDIATELY when mouse moves away!
            let show_bottom = popups_open 
                || in_bottom_hover
                || (pointer_down && self.is_bottom_hovered);

            if show_top != self.is_top_hovered || show_bottom != self.is_bottom_hovered {
                ctx.request_repaint();
            }

            // In fullscreen, hide cursor when idle over the video with no bars, dialogs, or menus open
            if is_fullscreen_active && is_idle && !in_top_hover && !in_bottom_hover && !show_top && !show_bottom && !self.has_open_dialog() && !self.subtitle_lookup.hud_open && !self.show_main_menu && !popups_open {
                ctx.set_cursor_icon(egui::CursorIcon::None);
            }

            // Keep visible fullscreen controls at interaction rate. The child video surface
            // sits below egui, so a slow egui tick makes only the controls look choppy.
            let fullscreen_tick = if show_top || show_bottom || pointer_down || popups_open {
                std::time::Duration::from_secs_f32(1.0 / self.config.fps_interaction.max(1) as f32)
            } else {
                std::time::Duration::from_millis(50)
            };
            ctx.request_repaint_after(fullscreen_tick);

            self.is_top_hovered = show_top;
            self.is_bottom_hovered = show_bottom;

            (show_top, show_bottom)
        };


        let mut titlebar_tooltip: Option<(Pos2, String)> = None;

        // =========================================================================
        // 1. TOP PANEL: DOCKED TITLEBAR (Exact height 32.0, autohidden in fullscreen)
        // =========================================================================
        if show_top_menu {
            show_top_control_surface(ui, &ctx, is_fullscreen_active, screen_w, screen_h, |ui| {
                    let prev_menu = self.show_main_menu;
                    let clean_title = if !stats.file_path.is_empty() {
                        std::path::Path::new(&stats.file_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| if stats.title.is_empty() { "VortexPlayer".to_string() } else { stats.title.clone() })
                    } else if !stats.title.is_empty() && stats.title != "VertoxPlayer" && stats.title != "VortexPlayer" && stats.title != "VertexPlayer" && stats.title != "Ready" {
                        stats.title.clone()
                    } else {
                        "VortexPlayer".to_string()
                    };

                    let formatted_title = {
                        let pl = self.playlist.lock().unwrap();
                        if pl.items.len() > 1 {
                            if let Some(idx) = pl.current_index {
                                format!("[{}/{}] {}", idx + 1, pl.items.len(), clean_title)
                            } else {
                                clean_title
                            }
                        } else {
                            clean_title
                        }
                    };

                    let clean_codec_badge = {
                        let raw = if !stats.video_codec.is_empty() {
                            stats.video_codec.as_str()
                        } else if !stats.audio_codec.is_empty() {
                            stats.audio_codec.as_str()
                        } else {
                            ""
                        };
                        if raw.is_empty() {
                            None
                        } else {
                            let first = raw.split(|c: char| c == '(' || c == '/' || c.is_whitespace()).next().unwrap_or(raw);
                            Some(first.to_uppercase())
                        }
                    };

                    let is_max_state = is_window_maximized_or_workarea(self.parent_hwnd, &ctx);
                    let tb_resp = TitleBar::render(
                        ui,
                        &formatted_title,
                        clean_codec_badge.as_deref(),
                        &mut self.config.always_on_top,
                        &mut self.show_main_menu,
                        &mut self.menu_anchor_pos,
                        &mut self.menu_position,
                        is_fullscreen_active,
                        is_max_state,
                        self.config.theme_mode,
                    );
                    titlebar_tooltip = tb_resp.tooltip;
                    if !prev_menu && self.show_main_menu {
                        self.menu_opened_frame = self.frame_counter;
                    }

                    if tb_resp.close_clicked {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    } else if tb_resp.double_clicked || tb_resp.toggle_maximize {
                        self.toggle_maximize_window(&ctx);
                    } else if tb_resp.drag_started {
                        if self.is_fullscreen {
                            self.set_fullscreen(&ctx, false);
                            self.pre_fullscreen_maximized = false;
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });
        }

        // =========================================================================
        // 2. BOTTOM PANEL: DOCKED CONTROL BAR (Adaptive height for Video / Music)
        // =========================================================================
        if show_bottom_menu {
            let is_song_mode = MusicBackgroundView::is_song(&stats);
            let bar_height = if is_song_mode {
                ControlBar::HEIGHT_MUSIC
            } else if is_fullscreen_active {
                ControlBar::HEIGHT_FULLSCREEN
            } else {
                ControlBar::HEIGHT_COMPACT
            };

            let is_docked_pl = self.show_playlist && !self.config.playlist_detached && !is_fullscreen_active;
            let sidebar_w = 330.0;
            let ctrl_w = if is_docked_pl { (screen_w - sidebar_w).max(0.0) } else { screen_w };

            show_bottom_control_surface(ui, &ctx, is_fullscreen_active, ctrl_w, screen_h, bar_height, |ui| {
                    let player_opt = self.player.as_ref().ok().map(|p| p.as_ref());
                    let actions = ControlBar::render(
                        ui,
                        player_opt,
                        &stats,
                        &mut *self.playlist.lock().unwrap(),
                        &mut self.bookmark_mgr,
                        &mut self.show_remaining_time,
                        self.music_view.cover_texture.as_ref(),
                        &self.config,
                        &mut self.seek_preview,
                        is_fullscreen_active,
                        self.show_playlist,
                    );

                        let active_tip_opt = actions.hover_tooltip.or(titlebar_tooltip);
                        if let Some((pos, ref tip)) = active_tip_opt {
                            // Universal cross-platform GPU tooltip renderer with crisp Vortex styling
                            let painter = ctx.layer_painter(egui::LayerId::new(
                                egui::Order::Tooltip,
                                egui::Id::new("control_bar_hover_tooltip"),
                            ));

                            let font_id = FontId::proportional(11.5);
                            let galley = ctx.fonts_mut(|f| f.layout_no_wrap(tip.clone(), font_id, Color32::WHITE));
                            let pad = Vec2::new(8.0, 4.5);
                            let tip_size = galley.size() + pad * 2.0;

                            let win_size = get_window_client_rect(&ctx).size();
                            let max_x = (win_size.x - tip_size.x - 8.0).max(8.0);
                            let tip_x = (pos.x - tip_size.x * 0.5).clamp(8.0, max_x);
                            
                            // If element is near top, display below element. If near bottom, display above element.
                            let tip_y = if pos.y < 60.0 {
                                let max_y = (win_size.y - tip_size.y - 8.0).max(4.0);
                                (pos.y + 4.0).clamp(4.0, max_y)
                            } else {
                                let max_y = (win_size.y - tip_size.y - 8.0).max(34.0);
                                (pos.y - tip_size.y - 6.0).clamp(34.0, max_y)
                            };

                            let tip_rect = Rect::from_min_size(Pos2::new(tip_x, tip_y), tip_size);
                            self.active_popup_rects.push(tip_rect);

                            painter.rect_filled(tip_rect, CornerRadius::same(4), crate::ui::theme::VortexTheme::current_skin().bg_panel);
                            painter.rect_stroke(tip_rect, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgb(48, 52, 65)), eframe::egui::StrokeKind::Inside);
                            painter.galley(tip_rect.min + pad, galley, Color32::from_rgb(235, 238, 245));
                        }

                        if let Some(card_r) = actions.hover_card_rect {
                            self.active_popup_rects.push(card_r);
                        }

                        if actions.toggle_play {
                            if stats.is_idle {
                                if let Some(target) = self.get_idle_play_target() {
                                    file_to_open = Some(target);
                                } else if let Some(file) = rfd::FileDialog::new().pick_file() {
                                    file_to_open = Some(file);
                                }
                            } else if let Ok(ref player) = self.player {
                                player.toggle_pause();
                                self.osd.show_play_pause(!stats.is_paused);
                            }
                        }
                        if actions.stop {
                            if let Ok(ref player) = self.player {
                                if !stats.file_path.is_empty() && stats.time_pos > 1.0 && self.pending_resume.is_none() {
                                    let save_pos = if stats.duration > 0.0 && stats.time_pos >= stats.duration - 8.0 { 0.0 } else { stats.time_pos };
                                    self.config.save_resume_time(&stats.file_path, save_pos);
                                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                }
                                self.prev_was_playing = false;
                                player.stop();
                                self.osd.show("⏹ Stopped".to_string(), 1200);
                            }
                        }
                        if actions.close_file {
                            self.close_current_media(&mut stats, &ctx);
                            file_to_open = None;
                        }
                        if actions.prev_track {
                            if let Some(p) = self.playlist.lock().unwrap().previous() {
                                file_to_open = Some(p);
                            }
                        }
                        if actions.next_track {
                            if let Some(p) = self.playlist.lock().unwrap().next() {
                                file_to_open = Some(p);
                            }
                        }
                        if actions.prev_chapter {
                            if let Ok(ref player) = self.player {
                                player.prev_chapter();
                                self.osd.show("Previous Chapter ⏮".to_string(), 1200);
                            }
                        }
                        if actions.next_chapter {
                            if let Ok(ref player) = self.player {
                                player.next_chapter();
                                self.osd.show("Next Chapter ⏭".to_string(), 1200);
                            }
                        }
                        if actions.skip_intro {
                            self.skip_intro_or_op(&stats);
                        }
                        if let Some(delta) = actions.seek_relative {
                            if let Ok(ref player) = self.player {
                                player.seek_relative(delta);
                            }
                        }
                        if actions.frame_step {
                            if let Ok(ref player) = self.player {
                                player.step_frame_forward();
                            }
                        }
                        if actions.open_file {
                            if let Some(file) = rfd::FileDialog::new().pick_file() {
                                file_to_open = Some(file);
                            }
                        }
                                                if actions.cycle_hdr_tone_mapping {
                            let curves = ["auto", "bt.2446a", "spline", "mobius", "reinhard", "hable"];
                            let curr = self.config.hdr_tone_mapping.to_lowercase();
                            let next_idx = match curves.iter().position(|&c| c == curr) {
                                Some(i) => (i + 1) % curves.len(),
                                None => 0,
                            };
                            let next_curve = curves[next_idx];
                            self.config.hdr_tone_mapping = next_curve.to_string();
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                            if let Ok(ref player) = self.player {
                                player.set_hdr_tone_mapping(next_curve);
                            }
                            let msg = format!("HDR Tone Mapping: {}", next_curve.to_uppercase());
                            self.osd.show(msg, 1500);
                        }
                                                if actions.toggle_hwdec {
                            let curr = self.config.hardware_decoding.clone();
                            let next_hw = if curr == "no" {
                                "auto-copy".to_string()
                            } else {
                                "no".to_string()
                            };
                            self.config.hardware_decoding = next_hw.clone();
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                            if let Ok(ref player) = self.player {
                                player.set_hwdec(&next_hw);
                            }
                            let msg = if next_hw != "no" {
                                "Hardware Decoding (H/W): Enabled (GPU Copy)"
                            } else {
                                "Hardware Decoding (S/W): Active (Software)"
                            };
                            self.osd.show(msg.to_string(), 1500);
                        }
                        if actions.toggle_wasapi_exclusive {
                            self.config.wasapi_exclusive = !self.config.wasapi_exclusive;
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                            if let Ok(ref player) = self.player {
                                player.set_wasapi_exclusive(self.config.wasapi_exclusive);
                            }
                            let msg = if self.config.wasapi_exclusive {
                                if cfg!(windows) {
                                    "WASAPI Exclusive: ON (Bit-Perfect Direct Output)"
                                } else {
                                    "Linux Exclusive Audio: ON (Bit-Perfect Direct Output)"
                                }
                            } else {
                                if cfg!(windows) {
                                    "WASAPI Exclusive: OFF (Windows Shared Mixer)"
                                } else {
                                    "Linux Exclusive Audio: OFF (Shared PipeWire/Pulse Mixer)"
                                }
                            };
                            self.osd.show(msg.to_string(), 1500);
                        }
                        if actions.open_audio_channels {
                            self.show_audio_channels_popup = !self.show_audio_channels_popup;
                            self.audio_channels_popup_pos = actions.open_audio_channels_pos;
                            self.menu_opened_frame = self.frame_counter;
                        }
                        if actions.open_speed_menu {
                            self.show_speed_popup = !self.show_speed_popup;
                            self.speed_popup_pos = actions.open_speed_menu_pos;
                            self.menu_opened_frame = self.frame_counter;
                        }
                        if actions.toggle_playlist {
                            self.toggle_playlist_unified(&ctx);
                        }
                        if actions.toggle_control_panel {
                            self.show_control_panel = !self.show_control_panel;
                        }
                        if actions.toggle_preferences {
                            self.show_preferences = !self.show_preferences;
                        }
                        if actions.toggle_bookmark_overlay {
                            self.show_bookmark_overlay = !self.show_bookmark_overlay;
                        }
                        if actions.toggle_ab_loop {
                            if self.bookmark_mgr.ab_loop.is_active {
                                self.bookmark_mgr.clear_ab_loop();
                                self.osd.show("[A-B Loop] Cleared".to_string(), 1200);
                            } else if self.bookmark_mgr.ab_loop.point_a.is_none() {
                                let t = self.bookmark_mgr.set_loop_a(stats.time_pos);
                                self.osd.show(format!("[A-B Loop] Set Point A: {}", t), 1500);
                            } else if self.bookmark_mgr.ab_loop.point_b.is_none() {
                                match self.bookmark_mgr.set_loop_b(stats.time_pos) {
                                    Ok(t) => self.osd.show(format!("[A-B Loop] Set Point B: {}", t), 1500),
                                    Err(e) => self.osd.show(format!("[A-B Loop] {}", e), 1500),
                                }
                            } else {
                                self.bookmark_mgr.toggle_ab_loop();
                                self.osd.show("[A-B Loop] Enabled".to_string(), 1200);
                            }
                        }
                        if actions.cycle_audio {
                            if let Ok(ref player) = self.player {
                                player.cycle_audio_track();
                            }
                        }
                        if actions.cycle_subtitle {
                            if let Ok(ref player) = self.player {
                                player.cycle_subtitle_track();
                            }
                        }
                        if actions.toggle_lyrics {
                            self.lyrics_overlay.toggle_enabled();
                            let state = if self.lyrics_overlay.is_enabled { "ON" } else { "OFF" };
                            self.osd.show(format!("Lyrics Overlay: {}", state), 1500);
                        }
                        if actions.toggle_lyrics_expanded {
                            self.lyrics_overlay.toggle_expanded();
                            let state = if self.lyrics_overlay.is_expanded { "Expanded" } else { "Mini" };
                            self.osd.show(format!("Lyrics Studio: {}", state), 1500);
                        }
                        if actions.toggle_word_lookup {
                            self.toggle_subtitle_word_hud(&ctx, &stats, true);
                        }
                        if actions.toggle_pip {
                            self.toggle_pip(&ctx);
                        }
                        if actions.cycle_repeat {
                            let mode = self.playlist.lock().unwrap().cycle_repeat_mode();
                            self.config.playlist_repeat_mode = match mode {
                                crate::playlist::RepeatMode::RepeatAll => "RepeatAll".to_string(),
                                crate::playlist::RepeatMode::RepeatTrack => "RepeatTrack".to_string(),
                                _ => "Off".to_string(),
                            };
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                            let msg = match mode {
                                crate::playlist::RepeatMode::RepeatAll => "Repeat: All Tracks",
                                crate::playlist::RepeatMode::RepeatTrack => "Repeat: Current Track",
                                crate::playlist::RepeatMode::Off => "Repeat: Off",
                            };
                            self.osd.show(msg.to_string(), 1500);
                        }
                        if actions.toggle_shuffle {
                            let is_shuf = self.playlist.lock().unwrap().toggle_shuffle();
                            self.config.playlist_shuffle = is_shuf;
                        let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                            let msg = if is_shuf { "Shuffle: ON" } else { "Shuffle: OFF" };
                            self.osd.show(msg.to_string(), 1500);
                        }
                        if actions.open_mediainfo {
                            self.show_mediainfo_dialog = true;
                            self.mediainfo_dialog.selected_tab = 1;
                        }
                        if actions.take_screenshot {
                            if let Ok(ref player) = self.player {
                                if let Some(pic_dir) = dirs::picture_dir() {
                                    let path = pic_dir.join(format!("VortexPlayer_{}.jpg", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
                                    player.take_screenshot(&path);
                                    self.osd.show("📸 Snapshot saved to Pictures".to_string(), 1500);
                                }
                            }
                        }
                        if actions.cycle_speed {
                            if let Ok(ref player) = self.player {
                                let current_spd = stats.speed;
                                let next_spd = if (current_spd - 1.0).abs() < 0.05 {
                                    1.2
                                } else if (current_spd - 1.2).abs() < 0.05 {
                                    1.5
                                } else if (current_spd - 1.5).abs() < 0.05 {
                                    2.0
                                } else if (current_spd - 2.0).abs() < 0.05 {
                                    0.8
                                } else {
                                    1.0
                                };
                                player.set_speed(next_spd);
                                self.config.playback_speed = next_spd;
                                self.osd.show(format!("Speed: {:.1}x", next_spd), 1200);
                            }
                        }
                        if actions.reset_speed {
                            if let Ok(ref player) = self.player {
                                player.set_speed(1.0);
                                self.config.playback_speed = 1.0;
                                self.osd.show("Speed: 1.0x (Normal)".to_string(), 1200);
                            }
                        }
                        if actions.open_audio_tracks_popup {
                            if let Ok(ref player) = self.player {
                                player.cycle_audio_track();
                            }
                        }
                        if actions.open_subtitle_tracks_popup {
                            if let Ok(ref player) = self.player {
                                player.cycle_subtitle_track();
                            }
                        }
                });
        }

        // =========================================================================
        // 3. CENTRAL PANEL: VIDEO VIEWPORT
        // =========================================================================
        let is_docked_pl = self.show_playlist && !self.config.playlist_detached && !self.is_fullscreen;
        let sidebar_w = 330.0;
        let pl_x = (screen_w - sidebar_w).max(0.0);
        let video_w = if is_docked_pl { pl_x } else { screen_w };

        if let Ok(ref player) = self.player {
            // The FBO is now sized to the video area (chrome excluded), so mpv
            // no longer needs to reserve the docked-playlist sidebar via its
            // own margin. Reset it to 0 in case a previous run set it.
            static LAST_RIGHT_MARGIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(99999);
            if LAST_RIGHT_MARGIN.swap(0, std::sync::atomic::Ordering::Relaxed) != 0 {
                player.set_property_string("video-margin-ratio-right", "0.0000");
            }
        }

        let is_song_playback = MusicBackgroundView::is_song(&stats);
        let is_active_video = !stats.is_idle && !stats.file_path.is_empty() && !is_song_playback;
        let central_fill = if is_active_video {
            Color32::BLACK
        } else {
            crate::ui::theme::VortexTheme::current_skin().bg_canvas
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(central_fill).inner_margin(Margin::ZERO))
            .show(ui, |ui| {
                let is_fullscreen_active = self.is_fullscreen;
                let client_rect = get_window_client_rect(ui.ctx());
                let effective_rect = if is_docked_pl {
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(video_w, screen_h))
                } else {
                    client_rect
                };
                let rect = effective_rect;
                // Reserve the docked chrome (title bar / control bar) so the
                // picture is never drawn underneath them: in windowed mode the
                // picture lives in the area between the top bar and the control
                // bar, where it is fully visible and letterboxed instead of cut.
                let (chrome_top, chrome_bottom) = if is_fullscreen_active || self.pip_mode.is_pip {
                    (0.0, 0.0)
                } else {
                    (TOP_BAR_HEIGHT, bar_h)
                };
                let video_rect = Rect::from_min_max(
                    Pos2::new(effective_rect.min.x, effective_rect.min.y + chrome_top),
                    Pos2::new(
                        effective_rect.max.x,
                        (effective_rect.max.y - chrome_bottom).max(effective_rect.min.y + chrome_top + 1.0),
                    ),
                );
                ui.set_clip_rect(effective_rect);
                let response = ui.allocate_rect(effective_rect, Sense::click_and_drag());
                self.last_video_rect = video_rect;

                // Lazily load CJK font only when filenames/titles actually contain CJK characters
                crate::ui::theme::VortexTheme::ensure_cjk_fonts_for_text(&ctx, &stats.file_path);
                if !stats.title.is_empty() {
                    crate::ui::theme::VortexTheme::ensure_cjk_fonts_for_text(&ctx, &stats.title);
                }

                // Render video into OpenGL framebuffer via mpv_render_context
                // Panels use Order::Foreground so they paint ON TOP of this
                let should_render_video = !is_song_playback && !stats.is_idle && !stats.file_path.is_empty();
                if let Ok(ref player) = self.player {
                    let player_clone = Arc::clone(player);
                    let surface_clone = Arc::clone(&self.video_surface);
                    let egui_ctx = ui.ctx().clone();
                    let video_rect_px = video_rect;
                    let callback = egui_glow::CallbackFn::new(move |info, painter| {
                        let gl = painter.gl();
                        if !should_render_video {
                            if let Ok(mut surface) = surface_clone.lock() {
                                if surface.fbo.is_some() {
                                    surface.destroy(gl.as_ref());
                                }
                            }
                            return;
                        }
                        let _ = player_clone.ensure_render_context(&egui_ctx);
                        let ppp = info.pixels_per_point;
                        let x0 = (video_rect_px.min.x * ppp).round() as i32;
                        let y0 = (video_rect_px.min.y * ppp).round() as i32;
                        let x1 = (video_rect_px.max.x * ppp).round() as i32;
                        let y1 = (video_rect_px.max.y * ppp).round() as i32;
                        let w = (x1 - x0).max(1);
                        let h = (y1 - y0).max(1);
                        let fb_h = info.screen_size_px[1] as i32;
                        let dst_x = x0;
                        let dst_y = fb_h - y1; // GL framebuffer origin is bottom-left
                        if let Ok(mut surface) = surface_clone.lock() {
                            surface.render_video(gl.as_ref(), &player_clone, w, h, dst_x, dst_y);
                        }
                    });
                    ui.painter().add(egui::PaintCallback {
                        rect: video_rect,
                        callback: Arc::new(callback),
                    });
                }

                let pointer_pos = ui.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
                let over_bars = if is_fullscreen_active {
                    pointer_pos.map_or(false, |p| {
                        (show_top_menu && p.y <= 48.0) || (show_bottom_menu && p.y >= screen_h - (bar_h + 20.0))
                    })
                } else {
                    false
                };
                let pointer_in_hud = pointer_pos.map_or(false, |p| {
                    (self.subtitle_lookup.hud_open
                        && self.subtitle_lookup.last_hud_rect.map_or(false, |r| r.contains(p)))
                        || (!self.subtitle_lookup.hud_open
                            && self.subtitle_lookup.last_hover_bar_rect.map_or(false, |r| r.contains(p)))
                });
                let over_active_popup = pointer_pos
                    .map_or(false, |p| self.active_popup_rects.iter().any(|r| r.contains(p)));
                let in_ui_overlay = over_bars
                    || pointer_in_hud
                    || over_active_popup
                    || self.has_open_dialog()
                    || self.show_main_menu
                    || self.show_speed_popup
                    || self.show_audio_channels_popup;

                // Locate active subtitle zone without painting debug overlays over white subtitle pixels
                let sub_loc = if !stats.is_idle
                    && !stats.file_path.is_empty()
                    && !is_song_playback
                    && stats.subtitles_visible
                    && self.config.subtitle_click_search
                    && !stats.current_sub_text.trim().is_empty()
                {
                    crate::ui::subtitle_lookup_dialog::locate_subtitle_words(
                        Some(ui.ctx()),
                        &crate::ui::subtitle_lookup_dialog::SubtitleLocateParams {
                            video_rect,
                            video_width: stats.video_width,
                            video_height: stats.video_height,
                            aspect_ratio: &stats.aspect_ratio,
                            sub_text: &stats.current_sub_text,
                            sub_ass: &stats.current_sub_ass,
                            sub_play_res: stats.sub_play_res,
                            sub_ass_style: stats.sub_ass_style,
                            config: &self.config,
                        },
                    )
                } else {
                    crate::ui::subtitle_lookup_dialog::SubtitleLocateResult {
                        pic_rect: crate::ui::subtitle_lookup_dialog::compute_picture_rect(
                            video_rect,
                            stats.video_width,
                            stats.video_height,
                            &stats.aspect_ratio,
                        ),
                        sub_zone: None,
                        word_hits: Vec::new(),
                    }
                };
                let sub_pic_rect = sub_loc.pic_rect;
                let sub_zone_opt = sub_loc.sub_zone;
                self.subtitle_lookup.hover_anchor_zones = sub_zone_opt.map(|sz| (sub_pic_rect, sz));

                let sub_zone_hovered = !in_ui_overlay
                    && sub_zone_opt.zip(pointer_pos).map_or(false, |(sz, p)| sz.contains(p));

                if sub_zone_hovered {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }

                // Double-click gestures (Toggle Play / Pause)
                let pointer_dbl = ui.input(|i| {
                        i.pointer.button_double_clicked(egui::PointerButton::Primary)
                            && i.pointer.hover_pos().map_or(false, |p| effective_rect.contains(p))
                    });

                    if !in_ui_overlay && !sub_zone_hovered && (response.double_clicked() || pointer_dbl) {
                        match self.config.double_click_action {
                            DoubleClickAction::ToggleFullscreen => {
                                self.toggle_fullscreen(ui.ctx());
                            }
                            DoubleClickAction::PlayPause => {
                                if let Ok(ref player) = self.player {
                                    player.toggle_pause();
                                    self.osd.show_play_pause(!stats.is_paused);
                                }
                            }
                            DoubleClickAction::MaximizeRestore => {
                                self.toggle_maximize_window(ui.ctx());
                            }
                        }
                    } else if !in_ui_overlay && response.clicked() {
                        if stats.is_idle {
                            if let Some(target) = self.get_idle_play_target() {
                                file_to_open = Some(target);
                            }
                        } else if !stats.file_path.is_empty() {
                            let click_pos = ui.input(|i| {
                                i.pointer.interact_pos()
                                    .or_else(|| i.pointer.hover_pos())
                                    .or_else(|| i.pointer.latest_pos())
                            });
                            let hit_sub = self.config.subtitle_click_search
                                && sub_zone_opt.zip(click_pos).map_or(false, |(sz, p)| sz.contains(p));
                            if hit_sub {
                                if let Some(sz) = sub_zone_opt {
                                    let was_playing = !stats.is_paused;
                                    self.subtitle_lookup.open_hud_for_sub(
                                        ui.ctx(),
                                        &stats.current_sub_text,
                                        sub_pic_rect,
                                        sz,
                                        None,
                                        was_playing,
                                    );
                                    if was_playing {
                                        if let Ok(ref player) = self.player {
                                            player.pause();
                                        }
                                    }
                                }
                            } else if self.subtitle_lookup.hud_open {
                                self.subtitle_lookup.close_hud();
                            }
                        }
                    }

                    // Window dragging by dragging video canvas (smooth moving in borderless windowed mode)
                    if !in_ui_overlay && !sub_zone_hovered && !self.is_fullscreen && !is_window_maximized_or_workarea(self.parent_hwnd, ui.ctx()) && response.drag_started() {
                        #[cfg(windows)]
                        if self.parent_hwnd != 0 {
                            use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
                            use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_SYSCOMMAND};
                            unsafe {
                                ReleaseCapture();
                                SendMessageW(self.parent_hwnd as _, WM_SYSCOMMAND, 0xF012 as _, 0);
                            }
                        }
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                    // Middle-click action configured via Preferences
                    if !in_ui_overlay && response.middle_clicked() {
                        match self.config.mouse_middle_click_action.as_str() {
                            "Mute" => {
                                if let Ok(ref player) = self.player {
                                    player.toggle_mute();
                                    self.osd.show_volume(stats.volume, !stats.is_muted);
                                }
                            }
                            "100PercentSize" => {
                                self.resize_window_to_preset(ui.ctx(), 1.0, &stats);
                            }
                            "Fullscreen" => {
                                self.toggle_fullscreen(ui.ctx());
                            }
                            _ => {
                                if let Ok(ref player) = self.player {
                                    player.toggle_pause();
                                    self.osd.show_play_pause(!stats.is_paused);
                                }
                            }
                        }
                    }

                    // Mouse wheel over video canvas (Configurable: Volume, Seek, Speed, SubtitleDelay)
                    // Only active during playback; disabled on idle screen so recent files list scrolls freely
                    let scroll_delta = ui.input(|i| {
                        if i.smooth_scroll_delta.y.abs() > 0.01 {
                            i.smooth_scroll_delta.y
                        } else {
                            let mut sum = 0.0;
                            for ev in &i.raw.events {
                                if let egui::Event::MouseWheel { delta, .. } = ev {
                                    sum += delta.y;
                                }
                            }
                            sum
                        }
                    });

                    if !stats.is_idle && !stats.file_path.is_empty() && !in_ui_overlay && response.hovered() && scroll_delta.abs() > 0.1 {
                        if let Ok(ref player) = self.player {
                            match self.config.mouse_wheel_action.as_str() {
                                "Seek" => {
                                    let delta_seek = if scroll_delta > 0.0 { 5.0 } else { -5.0 };
                                    player.seek_relative(delta_seek);
                                    self.osd.show_seek(stats.time_pos + delta_seek, stats.duration, Some(delta_seek));
                                }
                                "Speed" => {
                                    let delta_spd = if scroll_delta > 0.0 { 0.1 } else { -0.1 };
                                    let new_spd = (stats.speed + delta_spd).clamp(0.1, 4.0);
                                    player.set_speed(new_spd);
                                    self.config.playback_speed = new_spd;
                                    self.osd.show_speed(new_spd);
                                }
                                "SubtitleDelay" => {
                                    let delta_sub = if scroll_delta > 0.0 { 0.1 } else { -0.1 };
                                    let new_d = stats.subtitle_delay + delta_sub;
                                    player.set_subtitle_delay(new_d);
                                    self.osd.show_sub_delay_change(new_d, delta_sub);
                                }
                                _ => {
                                    let delta_vol = if scroll_delta > 0.0 { 2.0 } else { -2.0 };
                                    let next_vol = (stats.volume + delta_vol).clamp(0.0, self.config.volume_boost_limit);
                                    player.set_volume(next_vol);
                                    self.config.volume = next_vol;
                                    self.osd.show_volume(next_vol, stats.is_muted);
                                }
                            }
                            ctx.request_repaint();
                        }
                    }

                    // Modern Blurred Ambient Background View for Songs / Audio Playback
                    if let Ok(ref player) = self.player {
                        self.music_view.render(ui, player, effective_rect, &stats);
                    }

                    // Ultra-Modern Vortex Glassmorphic Idle Screen & Media Launchpad
                    if stats.is_idle || stats.file_path.is_empty() {
                        let top_bar_h = if show_top_menu { 32.0 } else { 0.0 };
                        let bottom_bar_h = if show_bottom_menu { bar_h } else { 0.0 };
                        let usable_top = effective_rect.top() + top_bar_h;
                        let usable_bottom = effective_rect.bottom() - bottom_bar_h;
                        let usable_h = (usable_bottom - usable_top).max(200.0);
                        let usable_center = Pos2::new(effective_rect.center().x, usable_top + usable_h * 0.5);

                        let has_recent = (!self.playback_history.entries.is_empty() || !self.config.recent_files.is_empty()) && self.config.show_recent_on_idle;

                        let entry_count = if has_recent {
                            if !self.playback_history.entries.is_empty() {
                                self.playback_history.entries.len().min(40)
                            } else {
                                self.config.recent_files.len().min(40)
                            }
                        } else {
                            0
                        };

                        let header_h = 100.0_f32; // Crest logo (32 radius), Title (22), Subtitle (14)
                        let gap = 14.0_f32;

                        let (logo_center_y, content_top_y, shelf_h_opt, is_recent_shelf) = if has_recent && entry_count > 0 {
                            let max_shelf_h = (usable_h * 0.74).clamp(380.0, 880.0);
                            let needed_h = (entry_count * 52 + 56) as f32;
                            let shelf_h = needed_h.clamp(160.0, max_shelf_h);
                            let total_block_h = header_h + gap + shelf_h;
                            let block_top = (usable_center.y - total_block_h * 0.5).max(usable_top + 16.0);
                            let logo_y = block_top + 32.0;
                            let shelf_top = block_top + header_h + gap;
                            (logo_y, shelf_top, Some(shelf_h), true)
                        } else {
                            let grid_h = 136.0_f32;
                            let total_block_h = header_h + gap + grid_h;
                            let block_top = (usable_center.y - total_block_h * 0.5).max(usable_top + 16.0);
                            let logo_y = block_top + 32.0;
                            let grid_top = block_top + header_h + gap;
                            (logo_y, grid_top, Some(grid_h), false)
                        };

                        let logo_pos = Pos2::new(usable_center.x, logo_center_y);

                        {
                            let painter = ui.painter();

                            // 1. Ambient Background Glow Behind Center Logo
                            let glow_radius = (usable_h * 0.35).min(rect.width() * 0.4).clamp(140.0, 260.0);
                            painter.circle_filled(
                                logo_pos,
                                glow_radius,
                                Color32::from_rgba_unmultiplied(245, 166, 35, 12),
                            );
                            painter.circle_filled(
                                logo_pos,
                                glow_radius * 0.65,
                                Color32::from_rgba_unmultiplied(60, 130, 240, 16),
                            );

                            // 2. Glowing Hero Vortex Crest
                            Icons::draw_vortex_hero_logo(painter, logo_pos, 32.0);

                            // 3. Bold Futuristic Title & Tagline
                            painter.text(
                                Pos2::new(usable_center.x, logo_center_y + 48.0),
                                Align2::CENTER_CENTER,
                                "VORTEX PLAYER",
                                FontId::proportional(24.0),
                                Color32::from_rgb(245, 248, 255),
                            );

                            painter.text(
                                Pos2::new(usable_center.x, logo_center_y + 72.0),
                                Align2::CENTER_CENTER,
                                "Ultra High-Fidelity Hardware Accelerated Media Engine",
                                FontId::proportional(11.5),
                                Color32::from_rgb(150, 160, 185),
                            );
                        }

                        if is_recent_shelf {
                            let shelf_h = shelf_h_opt.unwrap_or(240.0);
                            let shelf_w = (rect.width() * 0.78).clamp(960.0, 1480.0).min(rect.width() - 48.0);
                            let shelf_rect = Rect::from_min_size(
                                Pos2::new(usable_center.x - shelf_w * 0.5, content_top_y),
                                Vec2::new(shelf_w, shelf_h),
                            );

                            ui.painter().rect_filled(shelf_rect, CornerRadius::same(8), crate::ui::theme::VortexTheme::current_skin().bg_canvas);
                            ui.painter().rect_stroke(shelf_rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(38, 42, 56)), egui::StrokeKind::Inside);

                            let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(shelf_rect.shrink(8.0)));
                            child_ui.horizontal(|ui| {
                                ui.label(RichText::new("🕒 RECENTLY PLAYED").size(11.5).strong().color(VortexTheme::current_skin().accent_primary));
                                let total_items = if !self.playback_history.entries.is_empty() {
                                    self.playback_history.entries.len()
                                } else {
                                    self.config.recent_files.len()
                                };
                                if total_items > 0 {
                                    ui.label(RichText::new(format!("({} items)", total_items)).size(11.5).color(Color32::from_rgb(140, 148, 170)));
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button(RichText::new("🗑 Clear History").size(11.5)).clicked() {
                                        self.config.recent_files.clear();
                                    let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                        self.playback_history.entries.clear();
                                        self.playback_history.save();
                                    }
                                    if ui.button(RichText::new("📂 Open File (Ctrl+O)").size(11.5).strong().color(Color32::from_rgb(255, 215, 80))).clicked() {
                                        if let Some(file) = rfd::FileDialog::new().pick_file() {
                                            file_to_open = Some(file);
                                        }
                                    }
                                    if ui.button(RichText::new("🌐 Stream URL (Ctrl+U)").size(11.5)).clicked() {
                                        self.show_stream_url_dialog = true;
                                    }
                                });
                            });
                            child_ui.add_space(6.0);

                            egui::ScrollArea::vertical()
                                .max_height(shelf_h - 44.0)
                                .show(&mut child_ui, |ui| {
                                    if !self.playback_history.entries.is_empty() {
                                        for entry in self.playback_history.entries.iter().take(40) {
                                            let path_str = &entry.file_path;
                                            let pb = PathBuf::from(path_str);
                                            let file_name = &entry.file_name;
                                            let dir_str = pb.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                                            let resume_pos = if entry.last_position > 1.0 { entry.last_position } else { self.config.get_resume_time(path_str).unwrap_or(0.0) };
                                            let pct = if entry.duration > 0.0 { (entry.last_position / entry.duration * 100.0).clamp(0.0, 100.0) as u32 } else { 0 };

                                            let card = ui.group(|ui| {
                                                let card_w = ui.available_width();
                                                let action_w = 330.0;
                                                let text_w = (card_w - action_w - 75.0).max(180.0);

                                                ui.horizontal(|ui| {
                                                    // 1. Progress Indicator Pill (Left)
                                                    if entry.completed {
                                                        ui.label(RichText::new("✓").size(13.0).color(Color32::from_rgb(60, 200, 100)));
                                                    } else if pct > 0 {
                                                        ui.label(RichText::new(format!("{:2}%", pct)).size(11.5).strong().color(VortexTheme::current_skin().accent_primary));
                                                    } else {
                                                        ui.label(RichText::new("•").size(15.0).color(Color32::from_rgb(140, 145, 165)));
                                                    }

                                                    // Format badge
                                                    let ext = pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
                                                    if !ext.is_empty() {
                                                        ui.label(
                                                            RichText::new(format!(" {} ", ext))
                                                                .size(9.5)
                                                                .strong()
                                                                .color(Color32::from_rgb(175, 190, 220))
                                                                .background_color(Color32::from_rgb(26, 30, 42)),
                                                        );
                                                    }

                                                    // 2. Text Information (Wide space with title and path)
                                                    ui.allocate_ui_with_layout(Vec2::new(text_w, 32.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                                        let max_chars = (text_w / 7.0) as usize;
                                                        let short_name = crate::ui::safe_truncate_middle(&file_name, max_chars);
                                                        ui.label(RichText::new(short_name).strong().size(13.0).color(Color32::from_rgb(235, 238, 248)));

                                                        if !dir_str.is_empty() {
                                                            let max_dir_chars = (text_w / 6.5) as usize;
                                                            let short_dir = if dir_str.chars().count() > max_dir_chars {
                                                                let t: String = dir_str.chars().take(max_dir_chars.saturating_sub(3)).collect();
                                                                format!("{}...", t)
                                                            } else {
                                                                dir_str.clone()
                                                            };
                                                            ui.label(RichText::new(short_dir).size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                        }
                                                    });

                                                    // 3. Right-Aligned Actions & Metadata
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        if ui.button(RichText::new("▶ Play").strong().color(Color32::BLACK)).clicked() {
                                                            file_to_open = Some(pb.clone());
                                                        }
                                                        if resume_pos > 1.0 && entry.duration > 0.0 {
                                                            ui.label(RichText::new(format!("Resume {} / {}", format_time(resume_pos), format_time(entry.duration))).size(10.5).color(VortexTheme::current_skin().accent_primary));
                                                        } else if resume_pos > 1.0 {
                                                            ui.label(RichText::new(format!("Resume {}", format_time(resume_pos))).size(10.5).color(VortexTheme::current_skin().accent_primary));
                                                        } else if entry.duration > 0.0 {
                                                            ui.label(RichText::new(format_time(entry.duration)).size(10.5).color(Color32::from_rgb(160, 170, 195)));
                                                        }
                                                        if entry.watch_count > 1 {
                                                            ui.label(RichText::new(format!("×{}", entry.watch_count)).small().color(Color32::from_rgb(180, 140, 255)));
                                                        }
                                                        if !entry.last_played.is_empty() {
                                                            ui.label(RichText::new(&entry.last_played).size(10.5).color(Color32::from_rgb(115, 122, 140)));
                                                        }
                                                    });
                                                });
                                            });

                                            if card.response.clicked() {
                                                file_to_open = Some(pb.clone());
                                            }
                                        }
                                    } else {
                                        for path_str in self.config.recent_files.iter().take(40) {
                                            let pb = PathBuf::from(path_str);
                                            let file_name = pb.file_name().and_then(|n| n.to_str()).unwrap_or(path_str).to_string();
                                            let dir_str = pb.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                                            let resume_time = self.config.get_resume_time(path_str);

                                            let card = ui.group(|ui| {
                                                let card_w = ui.available_width();
                                                let action_w = 330.0;
                                                let text_w = (card_w - action_w - 75.0).max(180.0);

                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new("•").size(15.0).color(VortexTheme::current_skin().accent_primary));

                                                    let ext = pb.extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
                                                    if !ext.is_empty() {
                                                        ui.label(
                                                            RichText::new(format!(" {} ", ext))
                                                                .size(9.5)
                                                                .strong()
                                                                .color(Color32::from_rgb(175, 190, 220))
                                                                .background_color(Color32::from_rgb(26, 30, 42)),
                                                        );
                                                    }

                                                    ui.allocate_ui_with_layout(Vec2::new(text_w, 32.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                                        let max_chars = (text_w / 7.0) as usize;
                                                        let short_name = crate::ui::safe_truncate_middle(&file_name, max_chars);
                                                        ui.label(RichText::new(short_name).strong().size(13.0).color(Color32::from_rgb(235, 238, 248)));

                                                        if !dir_str.is_empty() {
                                                            let max_dir_chars = (text_w / 6.5) as usize;
                                                            let short_dir = if dir_str.chars().count() > max_dir_chars {
                                                                let t: String = dir_str.chars().take(max_dir_chars.saturating_sub(3)).collect();
                                                                format!("{}...", t)
                                                            } else {
                                                                dir_str.clone()
                                                            };
                                                            ui.label(RichText::new(short_dir).size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                        }
                                                    });

                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        if ui.button(RichText::new("▶ Play").strong().color(Color32::BLACK)).clicked() {
                                                            file_to_open = Some(pb.clone());
                                                        }
                                                        if let Some(rt) = resume_time {
                                                            ui.label(RichText::new(format!("Resume {}", format_time(rt))).size(10.5).color(VortexTheme::current_skin().accent_primary));
                                                        }
                                                    });
                                                });
                                            });

                                            if card.response.clicked() {
                                                file_to_open = Some(pb.clone());
                                            }
                                        }
                                    }
                                });
                        } else {
                            // 4 Modern Interactive Quick-Action Cards
                            let grid_w = 480.0_f32.min(rect.width() - 32.0);
                            let grid_top = content_top_y;
                            let grid_h = shelf_h_opt.unwrap_or(136.0);
                            let grid_rect = Rect::from_min_size(
                                Pos2::new(usable_center.x - grid_w * 0.5, grid_top),
                                Vec2::new(grid_w, grid_h),
                            );

                            let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(grid_rect));
                            child_ui.columns(2, |cols| {
                                // Card 1: Open Media File & Playlist
                                cols[0].vertical_centered(|ui| {
                                    if ui.add_sized(
                                        Vec2::new(ui.available_width(), 58.0),
                                        egui::Button::new(RichText::new("Open Media File\nCtrl + O").strong().size(13.0).color(Color32::from_rgb(255, 215, 80))),
                                    ).clicked() {
                                        if let Some(file) = rfd::FileDialog::new().pick_file() {
                                            file_to_open = Some(file);
                                        }
                                    }
                                    ui.add_space(8.0);
                                    if ui.add_sized(
                                        Vec2::new(ui.available_width(), 58.0),
                                        egui::Button::new(RichText::new("Playlist Manager\nF8 Key").strong().size(11.5).color(Color32::from_rgb(220, 225, 240))),
                                    ).clicked() {
                                        self.show_playlist = true;
                                    }
                                });

                                // Card 2: Stream URL & DSP Studio
                                cols[1].vertical_centered(|ui| {
                                    if ui.add_sized(
                                        Vec2::new(ui.available_width(), 58.0),
                                        egui::Button::new(RichText::new("Stream URL / Web\nCtrl + U").strong().size(13.0).color(Color32::from_rgb(100, 190, 255))),
                                    ).clicked() {
                                        self.show_stream_url_dialog = true;
                                    }
                                    ui.add_space(8.0);
                                    if ui.add_sized(
                                        Vec2::new(ui.available_width(), 58.0),
                                        egui::Button::new(RichText::new("DSP Equalizer Studio\nF7 Key").strong().size(11.5).color(Color32::from_rgb(220, 225, 240))),
                                    ).clicked() {
                                        self.show_control_panel = true;
                                    }
                                });
                            });
                        }

                        // 5. Bottom Keyboard Shortcuts Cheat Sheet Pill
                        let block_bottom = content_top_y + shelf_h_opt.unwrap_or(136.0);
                        if usable_bottom - block_bottom >= 38.0 {
                            let hint_w = 460.0_f32.min(rect.width() - 32.0);
                            let hint_y = ((block_bottom + usable_bottom) * 0.5).clamp(block_bottom + 16.0, usable_bottom - 14.0);
                            let hint_rect = Rect::from_center_size(
                                Pos2::new(usable_center.x, hint_y),
                                Vec2::new(hint_w, 22.0),
                            );
                            let p = ui.painter();
                            p.rect_filled(hint_rect, CornerRadius::same(11), Color32::from_rgba_unmultiplied(18, 20, 28, 190));
                            p.rect_stroke(hint_rect, CornerRadius::same(11), Stroke::new(0.8, Color32::from_rgb(40, 44, 58)), egui::StrokeKind::Inside);
                            p.text(
                                hint_rect.center(),
                                Align2::CENTER_CENTER,
                                "Space: Play/Pause  •  Enter: Fullscreen  •  M: Mute  •  [ / ]: Sub Delay  •  X / C: Speed  •  Tab: Stats",
                                FontId::proportional(10.5),
                                Color32::from_rgb(150, 155, 175),
                            );
                        }
                    }

                    // Diagnostics HUD MPV stats update (rendering handled in top layer 4)
                    if let Ok(player) = &self.player {
                        let ppp = ui.ctx().pixels_per_point();
                        let win_w = (rect.width() * ppp).round() as u32;
                        let win_h = (rect.height() * ppp).round() as u32;
                        player.update_osd_diagnostics_hud(self.osd.show_media_info, &stats, win_w, win_h);
                    }

                    // Real-Time Visualizer Suite
                    self.visualizer.render(ui, rect, &stats);

                    // Synchronized Karaoke Lyrics Overlay.
                    // Only fetch MediaInfo while there is genuinely a discovery
                    // attempt pending, so this never becomes per-frame work.
                    let mediainfo_cached = if self.lyrics_overlay.needs_discovery(&stats.file_path) {
                        crate::engine::mediainfo::get_mediainfo_text(&stats.file_path, &stats)
                    } else {
                        String::new()
                    };
                    self.lyrics_overlay.update_track(
                        &stats.file_path,
                        self.player.as_ref().ok().map(|p| p.as_ref()),
                        if mediainfo_cached.is_empty() { None } else { Some(&mediainfo_cached) },
                    );
                    self.lyrics_overlay.render(
                        ui,
                        self.player.as_ref().ok().map(|p| p.as_ref()),
                        rect,
                        stats.time_pos,
                        is_song_playback,
                    );

                    // Cinema Screen Matte / Ambient Curtains
                    self.cinema_matte.render_curtains(ui, rect);

                    // Modern UX 1: Hold-to-2x Speed Floating HUD Pill
                    if self.speed_hold_active {
                        ui.ctx().request_repaint();
                        let painter = ui.painter();
                        let hud_w = 175.0;
                        let hud_h = 36.0;
                        let hud_center = Pos2::new(rect.center().x, rect.top() + 65.0);
                        let hud_rect = Rect::from_center_size(hud_center, Vec2::new(hud_w, hud_h));

                        let time = ui.input(|i| i.time);
                        let pulse = 0.5 + 0.5 * (time * 8.0).sin() as f32;
                        let glow_color = Color32::from_rgba_unmultiplied(60, 160, 240, (18.0 + 22.0 * pulse) as u8);
                        painter.rect_filled(hud_rect.expand(3.0 * pulse), CornerRadius::same(18), glow_color);

                        painter.rect_filled(hud_rect, CornerRadius::same(18), Color32::from_rgba_unmultiplied(14, 16, 22, 235));
                        painter.rect_stroke(hud_rect, CornerRadius::same(18), Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 45)), eframe::egui::StrokeKind::Inside);

                        painter.text(
                            hud_center,
                            Align2::CENTER_CENTER,
                            "▶▶  2.0× Speed",
                            FontId::proportional(13.0),
                            Color32::from_rgb(240, 245, 255),
                        );
                    }

                    // Modern UX 2: Double-Tap / Arrow Seek Feedback (No garish yellow circles)
                    if let Some(ref rip) = self.ripple_seek {
                        let elapsed = rip.start_time.elapsed().as_secs_f32();
                        let duration = 0.50;
                        if elapsed < duration {
                            ui.ctx().request_repaint();
                            let painter = ui.painter();
                            let progress = (elapsed / duration).clamp(0.0, 1.0);
                            let alpha = ((1.0 - progress) * 255.0) as u8;

                            let (center_badge_x, icon_str) = if rip.is_forward {
                                (rect.right() - 110.0, format!("⏩ +{:.0}s", rip.accumulated_seconds))
                            } else {
                                (rect.left() + 110.0, format!("⏪ -{:.0}s", rip.accumulated_seconds))
                            };

                            let badge_center = Pos2::new(center_badge_x, rect.center().y);

                            // Clean, sleek frosted-glass pill badge (YouTube / Apple TV style, zero yellow circles)
                            let badge_rect = Rect::from_center_size(badge_center, Vec2::new(115.0, 42.0));
                            let badge_bg = Color32::from_rgba_unmultiplied(14, 16, 22, (alpha as f32 * 0.90) as u8);
                            let badge_border = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha as f32 * 0.22) as u8);
                            painter.rect_filled(badge_rect, CornerRadius::same(21), badge_bg);
                            painter.rect_stroke(badge_rect, CornerRadius::same(21), Stroke::new(1.2, badge_border), eframe::egui::StrokeKind::Inside);

                            let bounce = (elapsed * 18.0).sin() * 3.5;
                            let text_pos = badge_center + Vec2::new(if rip.is_forward { bounce } else { -bounce }, 0.0);
                            let text_color = Color32::from_rgba_unmultiplied(240, 245, 255, alpha);
                            painter.text(
                                text_pos,
                                Align2::CENTER_CENTER,
                                &icon_str,
                                FontId::proportional(15.0),
                                text_color,
                            );
                        }
                    }
                    if let Some(ref rip) = self.ripple_seek {
                        if rip.start_time.elapsed().as_secs_f32() >= 0.50 {
                            self.ripple_seek = None;
                        }
                    }

                    // Modern UX 3: Floating PiP Mini-Player UI
                    if self.pip_mode.is_pip {
                        let painter = ui.painter();

                        if response.drag_started() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }

                        let pip_hovered = ui.rect_contains_pointer(rect);
                        if pip_hovered {
                            // 1. Top Glass Header
                            let pip_top_rect = Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 32.0));
                            painter.rect_filled(
                                pip_top_rect,
                                CornerRadius::ZERO,
                                Color32::from_rgba_unmultiplied(12, 14, 20, 215),
                            );

                            let display_title = if !stats.title.is_empty() {
                                stats.title.clone()
                            } else {
                                std::path::Path::new(&stats.file_path)
                                    .file_name()
                                    .map(|f| f.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "Floating Player".to_string())
                            };

                            let title_rect = Rect::from_min_size(pip_top_rect.left_top() + Vec2::new(10.0, 0.0), Vec2::new(pip_top_rect.width() - 75.0, pip_top_rect.height()));
                            let title_galley = painter.layout_no_wrap(display_title, FontId::proportional(11.5), Color32::from_rgb(220, 225, 240));
                            painter.galley(Pos2::new(title_rect.left(), title_rect.center().y - title_galley.size().y * 0.5), title_galley, Color32::from_rgb(220, 225, 240));

                            // Restore Button
                            let btn_restore = Rect::from_min_size(
                                Pos2::new(rect.right() - 60.0, rect.top() + 4.0),
                                Vec2::new(26.0, 24.0),
                            );
                            let restore_resp = ui.interact(btn_restore, ui.id().with("pip_restore_btn"), Sense::click());
                            painter.rect_filled(
                                btn_restore,
                                CornerRadius::same(4),
                                if restore_resp.hovered() { Color32::from_rgb(80, 50, 150) } else { Color32::from_rgb(45, 35, 75) },
                            );
                            painter.text(
                                btn_restore.center(),
                                Align2::CENTER_CENTER,
                                "⤢",
                                FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                            if restore_resp.clicked() {
                                toggle_pip_requested = true;
                            }

                            // Close Button
                            let btn_close = Rect::from_min_size(
                                Pos2::new(rect.right() - 30.0, rect.top() + 4.0),
                                Vec2::new(26.0, 24.0),
                            );
                            let close_resp = ui.interact(btn_close, ui.id().with("pip_close_btn"), Sense::click());
                            painter.rect_filled(
                                btn_close,
                                CornerRadius::same(4),
                                if close_resp.hovered() { Color32::from_rgb(200, 40, 40) } else { Color32::from_rgb(65, 25, 25) },
                            );
                            painter.text(
                                btn_close.center(),
                                Align2::CENTER_CENTER,
                                "✕",
                                FontId::proportional(11.5),
                                Color32::WHITE,
                            );
                            if close_resp.clicked() {
                                toggle_pip_requested = true;
                            }

                            // 2. Central Quick Transport Controls (⏪ 5s, ▶ / ⏸, ⏩ 5s)
                            let cy = rect.center().y;
                            let btn_pip_rew = Rect::from_center_size(Pos2::new(rect.center().x - 48.0, cy), Vec2::new(32.0, 32.0));
                            let rew_resp = ui.interact(btn_pip_rew, ui.id().with("pip_rew_btn"), Sense::click());
                            painter.rect_filled(
                                btn_pip_rew,
                                CornerRadius::same(16),
                                if rew_resp.hovered() { Color32::from_rgba_unmultiplied(40, 45, 65, 230) } else { Color32::from_rgba_unmultiplied(20, 24, 35, 200) },
                            );
                            painter.text(btn_pip_rew.center(), Align2::CENTER_CENTER, "-5s", FontId::proportional(11.0), Color32::WHITE);
                            if rew_resp.clicked() {
                                if let Ok(ref player) = self.player {
                                    player.seek_relative(-5.0);
                                    self.trigger_ripple_seek(false, 5.0);
                                }
                            }

                            let btn_pip_play = Rect::from_center_size(Pos2::new(rect.center().x, cy), Vec2::new(38.0, 38.0));
                            let play_resp = ui.interact(btn_pip_play, ui.id().with("pip_play_btn"), Sense::click());
                            painter.rect_filled(
                                btn_pip_play,
                                CornerRadius::same(19),
                                if play_resp.hovered() { Color32::from_rgb(255, 210, 60) } else { Color32::from_rgb(240, 185, 40) },
                            );
                            painter.text(
                                btn_pip_play.center(),
                                Align2::CENTER_CENTER,
                                if stats.is_paused { "▶" } else { "⏸" },
                                FontId::proportional(13.0),
                                Color32::BLACK,
                            );
                            if play_resp.clicked() {
                                if let Ok(ref player) = self.player {
                                    player.toggle_pause();
                                    self.osd.show_play_pause(!stats.is_paused);
                                }
                            }

                            let btn_pip_fwd = Rect::from_center_size(Pos2::new(rect.center().x + 48.0, cy), Vec2::new(32.0, 32.0));
                            let fwd_resp = ui.interact(btn_pip_fwd, ui.id().with("pip_fwd_btn"), Sense::click());
                            painter.rect_filled(
                                btn_pip_fwd,
                                CornerRadius::same(16),
                                if fwd_resp.hovered() { Color32::from_rgba_unmultiplied(40, 45, 65, 230) } else { Color32::from_rgba_unmultiplied(20, 24, 35, 200) },
                            );
                            painter.text(btn_pip_fwd.center(), Align2::CENTER_CENTER, "+5s", FontId::proportional(11.0), Color32::WHITE);
                            if fwd_resp.clicked() {
                                if let Ok(ref player) = self.player {
                                    player.seek_relative(5.0);
                                    self.trigger_ripple_seek(true, 5.0);
                                }
                            }

                            // 3. Bottom Mini Seekbar Groove
                            let seek_h = 5.0;
                            let seek_margin = 10.0;
                            let seek_y = rect.bottom() - 12.0;
                            let seek_track = Rect::from_min_size(Pos2::new(rect.left() + seek_margin, seek_y), Vec2::new(rect.width() - seek_margin * 2.0, seek_h));

                            let seek_resp = ui.interact(seek_track.expand2(Vec2::new(0.0, 4.0)), ui.id().with("pip_mini_seek"), Sense::click_and_drag());
                            if let Some(pos) = seek_resp.interact_pointer_pos() {
                                if (seek_resp.clicked() || seek_resp.dragged()) && stats.duration > 0.0 {
                                    let frac = ((pos.x - seek_track.left()) / seek_track.width()).clamp(0.0, 1.0);
                                    if let Ok(ref player) = self.player {
                                        player.seek_percent((frac * 100.0) as f64);
                                    }
                                }
                            }

                            painter.rect_filled(seek_track, CornerRadius::same(2), Color32::from_rgba_unmultiplied(40, 45, 60, 200));
                            if stats.duration > 0.0 {
                                let played_w = seek_track.width() * (stats.percent_pos as f32 / 100.0).clamp(0.0, 1.0);
                                let played_rect = Rect::from_min_size(seek_track.min, Vec2::new(played_w, seek_h));
                                painter.rect_filled(played_rect, CornerRadius::same(2), Color32::from_rgb(255, 198, 45));
                            }
                        }
                    }

                    // Right-Click Context Menu Trigger (Opens precisely at mouse pointer)
                    // Only opens when right-clicking on the active video canvas, NEVER on bottom bar, seekbar, topbar, or playlist
                    let right_clicked = response.secondary_clicked()
                        || ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Secondary) || i.pointer.secondary_clicked());

                    if right_clicked {
                        let click_pos = ctx.input(|i| {
                            i.pointer.latest_pos()
                                .or_else(|| i.pointer.hover_pos())
                                .or_else(|| i.pointer.press_origin())
                                .or_else(|| i.pointer.interact_pos())
                        });
                        if let Some(pos) = click_pos {
                            let bottom_bar_zone = if is_fullscreen_active {
                                bar_h + 36.0
                            } else if is_song_playback {
                                bar_h + 20.0
                            } else {
                                bar_h + 26.0
                            };
                            let is_over_bottom_bar = show_bottom_menu && pos.y >= screen_h - bottom_bar_zone;
                            let is_over_top_bar = show_top_menu && pos.y <= 38.0;
                            let is_over_docked_pl = is_docked_pl && pos.x >= pl_x;
                            let is_over_popups = self.active_popup_rects.iter().any(|r| r.contains(pos))
                                || (self.subtitle_lookup.hud_open
                                    && self.subtitle_lookup.last_hud_rect.map_or(false, |r| r.contains(pos)))
                                || (!self.subtitle_lookup.hud_open
                                    && self.subtitle_lookup.last_hover_bar_rect.map_or(false, |r| r.contains(pos)));
                            let is_over_dialog = self.has_open_dialog() || self.show_speed_popup || self.show_audio_channels_popup;
                            let is_in_video_rect = effective_rect.contains(pos);

                            if is_in_video_rect && !is_over_bottom_bar && !is_over_top_bar && !is_over_docked_pl && !is_over_popups && !is_over_dialog {
                                self.menu_position = Some(pos);
                                self.menu_anchor_pos = None;
                                self.show_main_menu = true;
                                self.menu_opened_frame = self.frame_counter;
                            }
                        }
                    }
                });

        // =========================================================================
        // 4. DOCKED SIDEBAR PLAYLIST (Exact width 330.0, sits below 32px titlebar)
        // =========================================================================
        if is_docked_pl {
            let pl_top = 32.0;
            let pl_h = (screen_h - pl_top).max(100.0);
            let pl_rect = Rect::from_min_size(Pos2::new(pl_x, pl_top), Vec2::new(sidebar_w, pl_h));
            self.active_popup_rects.push(pl_rect);

            egui::Area::new(egui::Id::new("vortex_docked_playlist"))
                .fixed_pos(Pos2::new(pl_x, pl_top))
                .order(egui::Order::Foreground)
                .show(&ctx, |ui| {
                    ui.allocate_ui(Vec2::new(sidebar_w, pl_h), |ui| {
                        ui.set_width(sidebar_w);
                        ui.set_height(pl_h);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(14, 15, 18))
                            .stroke(Stroke::new(1.0, crate::ui::theme::VortexTheme::current_skin().bg_panel))
                            .inner_margin(Margin { left: 6, right: 6, top: 4, bottom: 6 })
                            .show(ui, |ui| {
                                let pl_actions = PlaylistPanel::render(
                                    ui,
                                    &mut *self.playlist.lock().unwrap(),
                                    Some(&stats.file_path),
                                    false,
                                    false,
                                    &mut self.drawer_tab,
                                    &stats,
                                    &self.bookmark_mgr,
                                    &self.subtitle_explorer.lines,
                                    &mut self.drawer_browser_dir,
                                    &mut self.drawer_browser_search,
                                    &mut self.drawer_sub_search,
                                    self.config.restore_last_playlist,
                                );
                                let mut _det = false;
                                let mut _pin = false;
                                let mut _cls = false;
                                self.handle_playlist_actions(&ctx, pl_actions, &stats, &mut file_to_open, false, &mut _det, &mut _pin, &mut _cls);
                            });
                    });
                });
        }

        // =========================================================================
        // EXTENDED POWER DIALOGS & OVERLAYS
        // =========================================================================
        let mut seek_target: Option<f64> = None;

        if self.show_peq_dialog {
            if let Ok(ref player) = self.player {
                if let Some(r) = self.peq_dialog.render(&ctx, &mut self.show_peq_dialog, &mut self.config.parametric_eq, player) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        if self.show_jump_time_dialog {
            if let Ok(ref player) = self.player {
                if let Some(r) = self.jump_time_dialog.render(&ctx, &mut self.show_jump_time_dialog, &stats, player) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        if self.bookmark_studio.is_open {
            self.bookmark_studio.render(&ctx, &mut self.bookmark_mgr, &stats.file_path, &mut seek_target);
        }

        // Live sync active subtitle line for search and lookup
        if stats.is_idle || stats.file_path.is_empty() {
            if self.subtitle_lookup.hud_open {
                self.subtitle_lookup.hud_open = false;
                self.subtitle_lookup.was_playing_before_hud = false;
                self.subtitle_lookup.last_hud_rect = None;
            }
        } else if !stats.current_sub_text.is_empty() {
            self.subtitle_lookup.current_text = stats.current_sub_text.clone();
            self.subtitle_explorer.record_live_cue(stats.time_pos, &stats.current_sub_text);
        }

        if self.subtitle_explorer.is_open {
            self.subtitle_explorer.current_time = stats.time_pos;
            self.subtitle_explorer.render(&ctx, &mut seek_target);
            if let Some(sub_path) = self.subtitle_explorer.pending_load_path.take() {
                if let Ok(ref p) = self.player {
                    p.load_external_subtitle(&sub_path.to_string_lossy());
                    self.osd.show(format!("Loaded: {}", sub_path.file_name().unwrap_or_default().to_string_lossy()), 2000);
                }
                self.record_external_media_file(&sub_path, false);
            }
        }

        if self.file_navigator.is_open {
            self.file_navigator.render(&ctx, &mut file_to_open);
        }

        if self.show_library_view {
            let (p, rect_opt) = self.library_view.render(&ctx, &mut self.show_library_view, &mut self.library);
            if let Some(p) = p {
                file_to_open = Some(p);
            }
            if let Some(r) = rect_opt {
                self.active_popup_rects.push(r);
            }
        }

        if self.network_browser.is_open {
            self.network_browser.render(&ctx, &mut file_to_open);
        }

                if let Ok(ref player) = self.player {
            self.record_dialog.render(&ctx, player);
        }
        self.contact_sheet_dialog.render(&ctx, &stats);

                self.gif_maker.render(&ctx, &stats);
        if let Ok(ref player) = self.player {
            self.device_capture.render(&ctx, player);
        }
        if let Some(r) = self.subtitle_lookup.render(&ctx, &self.config.subtitle_search_engine) {
            self.active_popup_rects.push(r);
        }
        let mut hud_osd_msg: Option<String> = None;
        let suppressed_hover = self.has_open_dialog() || self.show_main_menu || self.show_speed_popup || self.show_audio_channels_popup;
        if let Some(clicked_target) = self.subtitle_lookup.render_hover_word_bar(
            &ctx,
            &stats.current_sub_text,
            &self.config.subtitle_search_engine,
            self.config.subtitle_click_search && !stats.is_idle && !stats.file_path.is_empty(),
            suppressed_hover,
            mouse_pos,
            &mut hud_osd_msg,
        ) {
            if let Some((pic_r, sz)) = self.subtitle_lookup.hover_anchor_zones {
                let was_playing = !stats.is_paused;
                self.subtitle_lookup.open_hud_for_sub(
                    &ctx,
                    &stats.current_sub_text,
                    pic_r,
                    sz,
                    clicked_target.as_deref(),
                    was_playing,
                );
                if was_playing {
                    if let Ok(ref p) = self.player {
                        p.pause();
                    }
                }
            }
        }
        if let Some(hr) = self.subtitle_lookup.last_hover_bar_rect {
            self.active_popup_rects.push(hr);
        }
        if let Some(r) = self.subtitle_lookup.render_lightweight_hud(&ctx, &self.config.subtitle_search_engine, &mut hud_osd_msg) {
            self.active_popup_rects.push(r);
        }
        if let Some(msg) = hud_osd_msg {
            self.osd.show(msg, 2000);
        }
        if self.subtitle_lookup.take_should_resume() {
            if let Ok(ref p) = self.player {
                p.play();
            }
        }
        if let Some(sub_res) = self.subtitle_lookup.take_pending_download() {
            let url = if sub_res.download_url.starts_with("http://") || sub_res.download_url.starts_with("https://") {
                sub_res.download_url.clone()
            } else {
                let encoded = crate::ui::subtitle_lookup_dialog::url_encode(&sub_res.release_name);
                format!("https://www.opensubtitles.com/en/search-all/q-{}", encoded)
            };
            crate::ui::subtitle_lookup_dialog::SubtitleLookupDialog::open_url(&url);
            self.osd.show(
                format!("Opened OpenSubtitles for \"{}\" in browser", sub_res.release_name),
                3000,
            );
        }

        if let Ok(ref player) = self.player {
            self.shader_studio.render(&ctx, player);
            self.stereo_3d_dialog.render(&ctx, player);
            self.karaoke_studio.render(&ctx, player);
            self.subtitle_studio.render(&ctx, player);
            self.screen_capture.render(&ctx, player);
            self.iptv_guide.render(&ctx, player);
            self.logo_watermark.render(&ctx, player);
            self.disc_nav.render(&ctx, player);
            self.web_remote.render(&ctx, player, &stats);
            self.zoom_magnifier.render(&ctx, player);
            self.radio_directory.render(&ctx, player);
            self.damaged_file_repair.render(&ctx, player, &stats);
            self.binaural_crossfeed.render(&ctx, player);
            self.video_wall_matrix.render(&ctx, player);
            self.chapter_marker_dialog.render(&ctx, player, &stats, &mut self.config);
            self.audio_compressor.render(&ctx, player);
            self.video_crop.render(&ctx, player, stats.video_width, stats.video_height);
            self.goto_frame.render(&ctx, player, &stats);
            self.deinterlace_dialog.render(&ctx, player);
            self.ab_repeat_dialog.check_and_seek(player, stats.time_pos);
            self.ab_repeat_dialog.render(&ctx, player, &stats);
            self.motion_interpolation.render(&ctx, player, &stats);
            self.color_lut_dialog.render(&ctx, player);
            self.ai_audio.render(&ctx, player);
            self.loudness_radar.render(&ctx, player);
            self.motion_vector_inspector.render(&ctx, player, &stats);
            self.pitch_formant.render(&ctx, player);
        }

        self.boss_key_dialog.render(&ctx);
        if self.boss_key_dialog.take_restore_playback() {
            if let Ok(ref player) = self.player {
                player.set_property_bool("mute", false);
                player.set_property_bool("pause", false);
            }
        }
        self.cinema_matte.render(&ctx);

        // Confirmation dialog before permanently deleting a file from disk (Shift+Delete / Ctrl+Shift+Delete)
        if let Some(target_path) = self.pending_delete_confirm.clone() {
            let mut do_delete = false;
            let mut cancel_delete = false;
            let fname = target_path.file_name().unwrap_or_default().to_string_lossy().to_string();
            egui::Window::new("Confirm Permanent Delete")
                .id(egui::Id::new("vortex_confirm_delete_modal"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .show(&ctx, |ui| {
                    ui.label(RichText::new("Permanently delete this file from disk?").strong());
                    ui.label(RichText::new(&fname).monospace().color(Color32::from_rgb(245, 190, 120)));
                    ui.label(RichText::new("This bypasses Trash / Recycle Bin and cannot be undone.").small().color(Color32::from_rgb(200, 140, 140)));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new("Delete Permanently").color(Color32::WHITE)).fill(Color32::from_rgb(170, 45, 45))).clicked() {
                            do_delete = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel_delete = true;
                        }
                    });
                });
            if cancel_delete {
                self.pending_delete_confirm = None;
            } else if do_delete {
                self.pending_delete_confirm = None;
                let is_current = crate::engine::player::canonical_media_key(&stats.file_path)
                    == crate::engine::player::canonical_media_key(&target_path.to_string_lossy());
                if is_current {
                    if let Ok(ref p) = self.player {
                        p.close_media();
                    }
                }
                match std::fs::remove_file(&target_path) {
                    Ok(()) => {
                        let next_path = {
                            let mut pl = self.playlist_lock();
                            let pos = pl.items.iter().position(|it| it.path == target_path);
                            if let Some(idx) = pos {
                                pl.remove_at(idx);
                                if idx < pl.items.len() {
                                    pl.play_index(idx)
                                } else if !pl.items.is_empty() {
                                    let last = pl.items.len() - 1;
                                    pl.play_index(last)
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        };
                        self.toast.warning(format!("Deleted from disk: {}", fname));
                        if let Some(next) = next_path {
                            self.open_media_file(next);
                        }
                    }
                    Err(e) => {
                        self.toast.error_toast(format!("Delete failed: {}", e));
                    }
                }
            }
        }

        if let Some(r) = self.playback_history.render(&ctx, &mut file_to_open) {
            self.active_popup_rects.push(r);
        }

        self.broadcast_dialog.render(&ctx, &stats);
        if let Some(r) = self.auto_skip_dialog.render(
            &ctx,
            &mut self.bookmark_mgr,
            &mut self.config,
            &stats.chapters,
            self.player.as_ref().ok(),
            stats.time_pos,
            stats.duration,
        ) {
            self.active_popup_rects.push(r);
        }

        if self.show_debug_log_dialog {
            self.render_debug_log_dialog(&ctx, &stats);
        }

        if self.stats_for_nerds.is_open {
            let vid_size = self.last_video_rect.size();
            let (vw, vh) = if vid_size.x > 50.0 && vid_size.y > 50.0 {
                (vid_size.x, vid_size.y)
            } else {
                let s = ctx.content_rect().size();
                (s.x, s.y)
            };
            let ppp = ctx.pixels_per_point();
            if let Some(r) = self.stats_for_nerds.render(&ctx, &stats, vw, vh, ppp) {
                self.active_popup_rects.push(r);
            }
        }

        if let Some(st) = seek_target {
            if let Ok(ref player) = self.player {
                player.seek_absolute(st);
            }
        }

        // System Media Transport Controls (SMTC)
        if !self.smtc.is_initialized && self.parent_hwnd != 0 {
            self.smtc.init(self.parent_hwnd);
        }

        for cmd in self.smtc.poll_events() {
            if let Ok(ref player) = self.player {
                match cmd {
                    crate::engine::SmtcCommand::Play => player.play(),
                    crate::engine::SmtcCommand::Pause => player.pause(),
                    crate::engine::SmtcCommand::Toggle => {
                        player.toggle_pause();
                        self.osd.show_play_pause(!stats.is_paused);
                    }
                    crate::engine::SmtcCommand::Stop => player.stop(),
                    crate::engine::SmtcCommand::Next => {
                        let next_opt = self.playlist.lock().unwrap().next();
                        if let Some(next_file) = next_opt {
                            self.open_media_file(next_file);
                        }
                    }
                    crate::engine::SmtcCommand::Prev => {
                        let prev_opt = self.playlist.lock().unwrap().previous();
                        if let Some(prev_file) = prev_opt {
                            self.open_media_file(prev_file);
                        }
                    }
                    crate::engine::SmtcCommand::Seek(pos) => {
                        player.seek_absolute(pos.as_secs_f64());
                    }
                }
            }
        }

        let display_title = if !stats.title.is_empty() {
            stats.title.clone()
        } else if !stats.file_path.is_empty() {
            std::path::Path::new(&stats.file_path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "VortexPlayer".to_string())
        } else {
            "VortexPlayer".to_string()
        };

        let artist_opt = if !stats.artist.is_empty() {
            Some(stats.artist.as_str())
        } else {
            None
        };

        let album_opt = if !stats.album.is_empty() {
            Some(stats.album.as_str())
        } else {
            None
        };

        let cover_url_str = self.music_view.cached_cover_path.as_ref().and_then(|p| {
            if p.exists() {
                let s = p.to_string_lossy().replace('\\', "/");
                if s.starts_with('/') {
                    Some(format!("file://{}", s))
                } else {
                    Some(format!("file:///{}", s))
                }
            } else {
                None
            }
        });

        if self.config.smtc_enabled {
            self.smtc.update_metadata(
                &display_title,
                artist_opt,
                album_opt,
                cover_url_str.as_deref(),
                stats.duration,
                stats.time_pos,
                stats.is_paused,
                stats.is_idle,
            );
        }

        if self.parent_hwnd != 0 && self.config.taskbar_controls_enabled {
            self.taskbar.update_progress(
                self.parent_hwnd,
                stats.time_pos,
                stats.duration,
                stats.is_paused,
                stats.is_idle,
            );
            self.taskbar.update_thumbbar(self.parent_hwnd, stats.is_paused, stats.is_idle);
        }

        if stats.duration > 0.0 {
            let mut pl = self.playlist.lock().unwrap();
            if let Some(cur_idx) = pl.current_index {
                if let Some(item) = pl.items.get_mut(cur_idx) {
                    if item.duration_secs.is_none() || item.duration_secs == Some(0.0) {
                        item.duration_secs = Some(stats.duration);
                    }
                }
            }
        }

        // 4. OSD & TOAST NOTIFICATIONS OVERLAY (Top layer)
        // =========================================================================
        self.osd.is_new_message = false;
        self.osd.default_duration_ms = self.config.osd_duration_ms.clamp(500, 5000) as u64;
        self.osd.font_size = self.config.osd_font_size.clamp(12.0, 36.0);
        self.osd.render_ctx(&ctx, self.last_video_rect, &stats);

        // JASP: Trigger 5-tier Skip / JumpScare / Trakt metadata fetch on file change + Trakt scrobbling
        if !stats.is_idle && !stats.file_path.is_empty() {
            self.jasp.on_file_loaded(&stats.file_path, &self.config);
            if self.frame_counter % 15 == 0 {
                self.jasp.update_trakt_scrobble(&self.config, stats.is_paused, stats.is_idle, stats.percent_pos);
            }
        }

        // JASP: JumpScare warning & auto-skip
        if self.config.jasp_jumpscare_enabled && !stats.is_idle && !stats.is_paused {
            let mut scare_seek: Option<f64> = None;
            let mut scare_warn: Option<f64> = None;
            if let Ok(scares) = self.jasp.jumpscares.lock() {
                for (idx, sc) in scares.iter().enumerate() {
                    let dt = sc.time_sec - stats.time_pos;
                    if self.config.jasp_jumpscare_auto_skip
                        && dt <= 0.8
                        && dt >= -0.5
                        && !self.jasp.auto_skipped_scares.contains(&idx)
                    {
                        self.jasp.auto_skipped_scares.insert(idx);
                        scare_seek = Some(sc.time_sec + 2.5);
                        break;
                    } else if dt > 0.0 && dt <= 4.0 {
                        scare_warn = Some(dt);
                        break;
                    }
                }
            }
            if let Some(target) = scare_seek {
                if let Ok(ref p) = self.player {
                    p.seek_absolute(target);
                    self.osd.show("⚠ Auto-Skipped Jump Scare".to_string(), 1500);
                }
            } else if let Some(dt) = scare_warn {
                let warn_pos = Pos2::new(screen_w - 196.0, 52.0);
                let warn_rect = Rect::from_min_size(warn_pos, Vec2::new(176.0, 28.0));
                egui::Area::new(egui::Id::new("vortex_jumpscare_warn"))
                    .fixed_pos(warn_pos)
                    .order(egui::Order::Foreground)
                    .show(&ctx, |ui| {
                        let p = ui.painter();
                        p.rect_filled(warn_rect, CornerRadius::same(6), Color32::from_rgba_unmultiplied(120, 24, 24, 225));
                        p.rect_stroke(warn_rect, CornerRadius::same(6), Stroke::new(1.0, Color32::from_rgb(255, 110, 90)), egui::StrokeKind::Inside);
                        p.text(
                            warn_rect.center(),
                            Align2::CENTER_CENTER,
                            format!("⚠ Jump Scare in {:.0}s", dt.ceil()),
                            FontId::proportional(11.5),
                            Color32::WHITE,
                        );
                    });
            }
        }

        // JASP 5-Tier Smart Skip check (AnimeSkip -> SkipDB -> IntroHater -> AniSkip -> IntroDB)
        let active_jasp_skip: Option<(usize, f64, String, String)> = if self.config.jasp_smart_skip_enabled && !stats.is_idle {
            self.jasp.skip_segments.lock().ok().and_then(|segs| {
                segs.iter().enumerate().find_map(|(idx, s)| {
                    if stats.time_pos >= s.start_sec && stats.time_pos < s.end_sec - 0.5 {
                        Some((idx, s.end_sec, s.kind.label().to_string(), s.source.clone()))
                    } else {
                        None
                    }
                })
            })
        } else {
            None
        };

        if let Some((idx, end_sec, ref label, ref source)) = active_jasp_skip {
            if self.config.jasp_smart_skip_auto && !self.jasp.auto_skipped_segments.contains(&idx) {
                self.jasp.auto_skipped_segments.insert(idx);
                if let Ok(ref p) = self.player {
                    p.seek_absolute(end_sec);
                    self.osd.show(format!("⏭ {} ({})", label, source), 1500);
                }
            }
        }

        // Floating "Skip Intro / OP" Button (Netflix / Crunchyroll style)
        let mut do_skip_intro = false;
        let mut jasp_skip_target: Option<(f64, String)> = None;
        let mut skip_intro_active_rect: Option<Rect> = None;
        if !is_song_mode && !stats.is_idle && stats.duration > 30.0 {
            let current_ch_idx = stats.chapters.iter().position(|c| {
                if let Some(next_c) = stats.chapters.iter().find(|n| n.index == c.index + 1) {
                    stats.time_pos >= c.time_pos && stats.time_pos < next_c.time_pos
                } else {
                    stats.time_pos >= c.time_pos
                }
            });

            let current_ch = current_ch_idx.and_then(|idx| stats.chapters.get(idx));

            let is_op_or_intro = active_jasp_skip.is_some()
                || if let Some(ch) = current_ch {
                    self.config.matches_skip_chapter(&ch.title)
                } else {
                    stats.time_pos < 90.0 && stats.duration > 180.0
                };

            let seg_key = if let Some((idx, _, _, _)) = active_jasp_skip {
                Some(format!("{}:jasp:{}", stats.file_path, idx))
            } else if is_op_or_intro {
                Some(format!("{}:{:?}", stats.file_path, current_ch_idx))
            } else {
                None
            };

            if let Some(key) = seg_key {
                // If entering an intro segment for the first time, start 5-second timer
                if self.intro_segment_key.as_ref() != Some(&key) {
                    self.intro_segment_key = Some(key);
                    self.intro_btn_shown_at = Some(std::time::Instant::now());
                } else if stats.time_pos + 4.0 < self.intro_last_time_pos || (stats.time_pos < 2.0 && self.intro_last_time_pos >= 2.0) {
                    // User sought backwards significantly or back to start: re-show for 5 seconds
                    self.intro_btn_shown_at = Some(std::time::Instant::now());
                }
            } else {
                self.intro_segment_key = None;
                self.intro_btn_shown_at = None;
            }
            self.intro_last_time_pos = stats.time_pos;

            if let Some(shown_at) = self.intro_btn_shown_at {
                let bar_h = if is_fullscreen_active { ControlBar::HEIGHT_FULLSCREEN } else { ControlBar::HEIGHT_COMPACT };
                let btn_w = 132.0;
                let btn_h = 32.0;
                let btn_pos = Pos2::new(screen_w - btn_w - 24.0, screen_h - bar_h - btn_h - 16.0);
                let btn_rect = Rect::from_min_size(btn_pos, Vec2::new(btn_w, btn_h));

                let is_hovered = ctx.input(|i| {
                    i.pointer.hover_pos().map_or(false, |pos| btn_rect.contains(pos))
                });

                // While user hovers over the button, hold the timer so it doesn't vanish while clicking
                if is_hovered {
                    self.intro_btn_shown_at = Some(std::time::Instant::now() - std::time::Duration::from_millis(3500));
                }

                let elapsed = shown_at.elapsed().as_secs_f32();
                if elapsed < 5.0 || is_hovered {
                    skip_intro_active_rect = Some(btn_rect);

                    // Smoothly fade out during the last 0.5s (between 4.5s and 5.0s)
                    let alpha = if elapsed >= 4.5 && !is_hovered {
                        ((5.0 - elapsed) / 0.5).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };

                    egui::Area::new(egui::Id::new("vortex_floating_skip_intro_btn"))
                        .fixed_pos(btn_pos)
                        .order(egui::Order::Foreground)
                        .show(&ctx, |ui| {
                            let resp = ui.interact(btn_rect, ui.id().with("btn_skip_intro_osd"), egui::Sense::click());
                            let p = ui.painter();
                            let bg = if resp.hovered() {
                                Color32::from_rgba_unmultiplied(32, 38, 52, (240.0 * alpha) as u8)
                            } else {
                                Color32::from_rgba_unmultiplied(18, 22, 32, (220.0 * alpha) as u8)
                            };
                            let stroke_col = if resp.hovered() {
                                Color32::from_rgba_unmultiplied(255, 197, 36, (255.0 * alpha) as u8)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, (60.0 * alpha) as u8)
                            };
                            let text_col = if resp.hovered() {
                                Color32::from_rgba_unmultiplied(255, 197, 36, (255.0 * alpha) as u8)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * alpha) as u8)
                            };

                            p.rect_filled(btn_rect, CornerRadius::same(6), bg);
                            p.rect_stroke(btn_rect, CornerRadius::same(6), Stroke::new(1.0, stroke_col), egui::StrokeKind::Inside);
                            let btn_label = if let Some((_, _, ref lbl, _)) = active_jasp_skip {
                                format!("⏭ {}", lbl)
                            } else {
                                "⏭ Skip Intro (S)".to_string()
                            };
                            p.text(
                                btn_rect.center(),
                                Align2::CENTER_CENTER,
                                btn_label,
                                FontId::proportional(11.5),
                                text_col,
                            );

                            if resp.clicked() {
                                if let Some((_, end_sec, ref lbl, _)) = active_jasp_skip {
                                    jasp_skip_target = Some((end_sec, lbl.clone()));
                                } else {
                                    do_skip_intro = true;
                                }
                            }
                        });

                    // Continuously repaint while countdown/fade is active
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
        }

        // Render toasts with collision avoidance against floating playback controls
        let screen_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(screen_w, screen_h));
        self.toast.anchor = self.config.toast_position;
        self.toast.render_with_avoidance(&ctx, screen_rect, skip_intro_active_rect);

        if let Some((end_sec, lbl)) = jasp_skip_target {
            if let Ok(ref p) = self.player {
                p.seek_absolute(end_sec);
                self.osd.show(format!("⏭ {}", lbl), 1200);
            }
        } else if do_skip_intro {
            self.skip_intro_or_op(&stats);
        }

        // =========================================================================
        // 5. MODAL DIALOGS & POPUPS
        // =========================================================================
        if self.show_main_menu {
            let win_size = get_window_client_rect(&ctx).size();
            let raw_pos = self.menu_position.unwrap_or(Pos2::new(6.0, 32.0));
            let menu_w = 300.0;
            let cached_h: Option<f32> = ctx.data(|d| d.get_temp(egui::Id::new("vortex_context_menu_height")));
            let full_menu_h = cached_h.unwrap_or(440.0);

            // X: open directly at cursor / button, flip left if overflowing right edge
            let clamped_x = if raw_pos.x + menu_w > win_size.x - 6.0 {
                (raw_pos.x - menu_w).max(4.0)
            } else {
                raw_pos.x.max(4.0)
            };

            // Y: If full menu fits in window height, shift up just enough so it never overflows bottom edge.
            // When menu fits, we NEVER want it to scroll!
            let available_window_h = (win_size.y - 12.0).max(100.0);
            let menu_fits_in_window = available_window_h >= full_menu_h;

            let clamped_y = if menu_fits_in_window {
                if raw_pos.y + full_menu_h > win_size.y - 6.0 {
                    (win_size.y - full_menu_h - 6.0).max(4.0)
                } else {
                    raw_pos.y.max(4.0)
                }
            } else {
                4.0
            };

            let menu_pos = Pos2::new(clamped_x, clamped_y);
            let available_menu_h = (win_size.y - clamped_y - 6.0).max(120.0);
            let popup_h = full_menu_h.min(available_menu_h);
            self.active_popup_rects.push(Rect::from_min_size(menu_pos, Vec2::new(menu_w, popup_h)));
            let player_opt = self.player.as_ref().ok().map(|p| p.as_ref());
            let mut close_menu = false;
            let mut menu_toggle_fullscreen = false;
            let mut menu_exit_fullscreen = false;
            let mut menu_resize_window_factor: Option<f32> = None;
            let mut menu_center_window = false;
            let mut menu_snap_aspect_ratio = false;
            let mut menu_skip_intro = false;
            let mut menu_toggle_playlist = false;
            let mut menu_close_file = false;
            let mut menu_toggle_pip = false;
            let mut menu_toggle_maximize = false;

            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_menu = true;
            }

            let mut pending_ext_record: Option<(PathBuf, bool)> = None;
            let area_resp = egui::Area::new(egui::Id::new("vortex_context_menu").with(self.menu_opened_frame))
                .order(egui::Order::Tooltip)
                .fixed_pos(menu_pos)
                .pivot(egui::Align2::LEFT_TOP)
                .movable(false)
                .show(&ctx, |ui| {
                    ui.style_mut().animation_time = 0.0;
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(16, 18, 26, 252))
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::ZERO)
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 32,
                            spread: 2,
                            color: Color32::from_black_alpha(210),
                        })
                        .inner_margin(Margin::symmetric(4, 6))
                        .show(ui, |ui| {
                    let menu_actions = if menu_fits_in_window {
                        // When the menu fits, render it directly without ScrollArea so it NEVER scrolls or truncates!
                        VortexMenu::render(
                            ui,
                            player_opt,
                            &stats,
                            &mut *self.playlist.lock().unwrap(),
                            &mut self.config,
                            &mut self.bookmark_mgr,
                        )
                    } else {
                        // Only scroll if window is physically too small to fit the menu
                        egui::ScrollArea::vertical()
                            .max_height(available_menu_h)
                            .auto_shrink([true, true])
                            .show(ui, |ui| {
                                VortexMenu::render(
                                    ui,
                                    player_opt,
                                    &stats,
                                    &mut *self.playlist.lock().unwrap(),
                                    &mut self.config,
                                    &mut self.bookmark_mgr,
                                )
                            })
                            .inner
                    };

                    if menu_actions.close_menu {
                        self.show_main_menu = false;
                    }

                    // All fullscreen entry/exit requests go through VortexApp so
                    // the native video child and egui use the same bounds.
                    if menu_actions.toggle_fullscreen {
                        menu_toggle_fullscreen = true;
                    }
                    if menu_actions.exit_fullscreen {
                        menu_exit_fullscreen = true;
                    }
                    if let Some(factor) = menu_actions.resize_window_factor {
                        menu_resize_window_factor = Some(factor);
                    }
                    if menu_actions.center_window {
                        menu_center_window = true;
                    }
                    if menu_actions.snap_aspect_ratio {
                        menu_snap_aspect_ratio = true;
                    }

                    if menu_actions.open_file {
                        self.show_main_menu = false;
                        if let Some(file) = rfd::FileDialog::new().pick_file() {
                            file_to_open = Some(file);
                        }
                    }
                    if menu_actions.open_folder {
                        self.show_main_menu = false;
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            folder_to_open = Some(folder);
                        }
                    }
                    if menu_actions.open_url {
                        self.show_main_menu = false;
                        self.show_stream_url_dialog = true;
                    }
                    if menu_actions.open_new_window {
                        self.show_main_menu = false;
                        Self::spawn_new_player_instance();
                    }
                    if menu_actions.quit_app {
                        self.show_main_menu = false;
                        self.allow_close_to_exit = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if menu_actions.load_audio {
                        self.show_main_menu = false;
                        if let Some(aud) = rfd::FileDialog::new()
                            .add_filter("Audio Tracks", &["mka", "ac3", "dts", "eac3", "aac", "m4a", "mp3", "flac", "wav", "opus", "ogg", "wma"])
                            .pick_file()
                        {
                            if let Some(p) = player_opt {
                                p.load_external_audio(&aud.to_string_lossy());
                                self.osd.show(
                                    format!("Audio Track Added: {}", aud.file_name().unwrap_or_default().to_string_lossy()),
                                    2000,
                                );
                            }
                            pending_ext_record = Some((aud, true));
                        }
                    }
                    if menu_actions.load_subtitle {
                        self.show_main_menu = false;
                        if let Some(sub) = rfd::FileDialog::new().add_filter("Subtitles", &["srt", "ass", "ssa", "vtt", "smi"]).pick_file() {
                            if let Some(p) = player_opt {
                                Self::load_subtitle_file_into_player(p, &sub, false);
                                self.subtitle_explorer.load_file(&sub);
                            }
                            pending_ext_record = Some((sub, false));
                        }
                    }
                    if menu_actions.load_secondary_subtitle {
                        self.show_main_menu = false;
                        if let Some(sub) = rfd::FileDialog::new().add_filter("Subtitles", &["srt", "ass", "ssa", "vtt", "smi"]).pick_file() {
                            if let Some(p) = player_opt {
                                Self::load_subtitle_file_into_player(p, &sub, true);
                                p.set_secondary_subtitle_pos(self.config.subtitle_secondary_pos);
                                self.osd.show(
                                    format!("2nd Subtitle Loaded: {}", sub.file_name().unwrap_or_default().to_string_lossy()),
                                    2000,
                                );
                            }
                            pending_ext_record = Some((sub, false));
                        }
                    }
                    if menu_actions.toggle_playlist {
                            self.show_main_menu = false;
                            menu_toggle_playlist = true;
                        }
                        if menu_actions.toggle_lyrics {
                            self.show_main_menu = false;
                            self.lyrics_overlay.toggle_enabled();
                            let state = if self.lyrics_overlay.is_enabled { "ON" } else { "OFF" };
                            self.osd.show(format!("Lyrics Overlay: {}", state), 1500);
                        }
                        if menu_actions.toggle_lyrics_expanded {
                            self.show_main_menu = false;
                            self.lyrics_overlay.toggle_expanded();
                            let state = if self.lyrics_overlay.is_expanded { "Expanded" } else { "Mini" };
                            self.osd.show(format!("Lyrics Studio: {}", state), 1500);
                        }
                        if menu_actions.load_lyrics_file {
                            self.show_main_menu = false;
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Lyrics / Subtitles", &["lrc", "txt", "srt"])
                                .pick_file()
                            {
                                if self.lyrics_overlay.load_from_file(&path) {
                                    self.osd.show(format!("Loaded Lyrics: {}", path.file_name().unwrap_or_default().to_string_lossy()), 2000);
                                }
                            }
                        }
                        if menu_actions.toggle_control_panel {
                            self.show_main_menu = false;
                            self.show_control_panel = !self.show_control_panel;
                        }
                        if menu_actions.toggle_preferences {
                            self.show_main_menu = false;
                            self.show_preferences = !self.show_preferences;
                        }
                        if menu_actions.open_subtitle_preferences {
                            self.show_main_menu = false;
                            self.show_preferences = true;
                            self.preferences_dialog.active_category = "Subtitles".to_string();
                            self.preferences_dialog.active_sub_category = "Font & Typography".to_string();
                        }
                        if menu_actions.toggle_bookmark_overlay {
                            self.show_main_menu = false;
                            self.show_bookmark_overlay = !self.show_bookmark_overlay;
                        }
                        if menu_actions.toggle_media_info {
                            self.show_main_menu = false;
                            self.show_mediainfo_dialog = true;
                        }
                        if menu_actions.open_file_info {
                            self.show_main_menu = false;
                            self.show_mediainfo_dialog = true;
                            self.mediainfo_dialog.selected_tab = 1;
                        }
                        if menu_actions.toggle_stereo_3d {
                            self.show_main_menu = false;
                            self.stereo_3d_dialog.is_open = true;
                        }
                        if menu_actions.toggle_karaoke {
                            self.show_main_menu = false;
                            self.karaoke_studio.is_open = true;
                        }
                        if menu_actions.toggle_subtitle_studio {
                            self.show_main_menu = false;
                            self.subtitle_studio.is_open = true;
                        }
                        if menu_actions.open_subtitle_convert {
                            self.show_main_menu = false;
                            self.subtitle_convert_dialog.is_open = true;
                        }
                        if menu_actions.toggle_ai_dub {
                            self.show_main_menu = false;
                            self.ai_dub_dialog.open_for_current_media(&stats);
                        }
                        if menu_actions.toggle_screen_capture {
                            self.show_main_menu = false;
                            self.screen_capture.is_open = true;
                        }
                        if menu_actions.toggle_iptv_guide {
                            self.show_main_menu = false;
                            self.iptv_guide.is_open = true;
                        }
                        if menu_actions.toggle_logo_watermark {
                            self.show_main_menu = false;
                            self.logo_watermark.is_open = true;
                        }
                        if menu_actions.toggle_disc_nav {
                            self.show_main_menu = false;
                            self.disc_nav.is_open = true;
                        }
                        if menu_actions.toggle_web_remote {
                            self.show_main_menu = false;
                            self.web_remote.is_open = true;
                        }
                        if menu_actions.toggle_zoom_magnifier {
                            self.show_main_menu = false;
                            self.zoom_magnifier.is_open = true;
                        }
                        if menu_actions.toggle_radio_directory {
                            self.show_main_menu = false;
                            self.radio_directory.is_open = true;
                        }
                        if menu_actions.toggle_damaged_file_repair {
                            self.show_main_menu = false;
                            self.damaged_file_repair.is_open = true;
                        }
                        if menu_actions.toggle_binaural_crossfeed {
                            self.show_main_menu = false;
                            self.binaural_crossfeed.is_open = true;
                        }
                        if menu_actions.toggle_video_wall {
                            self.show_main_menu = false;
                            self.video_wall_matrix.is_open = true;
                        }
                        if menu_actions.toggle_chapter_marker {
                            self.show_main_menu = false;
                            self.chapter_marker_dialog.is_open = true;
                        }
                        if menu_actions.toggle_auto_skip_dialog {
                            self.show_main_menu = false;
                            self.auto_skip_dialog.is_open = true;
                            ctx.request_repaint();
                        }
                        if menu_actions.skip_intro {
                            self.show_main_menu = false;
                            menu_skip_intro = true;
                        }
                        if menu_actions.toggle_audio_compressor {
                            self.show_main_menu = false;
                            self.audio_compressor.is_open = true;
                        }
                        if menu_actions.toggle_video_crop {
                            self.show_main_menu = false;
                            self.video_crop.is_open = true;
                        }
                        if menu_actions.toggle_goto_frame {
                            self.show_main_menu = false;
                            self.goto_frame.is_open = true;
                        }
                        if menu_actions.toggle_playback_history {
                            self.show_main_menu = false;
                            self.playback_history.is_open = true;
                            ctx.request_repaint();
                        }
                        if menu_actions.close_file {
                            self.show_main_menu = false;
                            menu_close_file = true;
                        }
                        if menu_actions.toggle_deinterlace {
                            self.show_main_menu = false;
                            self.deinterlace_dialog.is_open = true;
                        }
                        if menu_actions.toggle_ab_repeat {
                            self.show_main_menu = false;
                            self.ab_repeat_dialog.is_open = true;
                        }
                        if menu_actions.toggle_boss_key {
                            self.show_main_menu = false;
                            if let Ok(player) = &self.player {
                                self.boss_key_dialog.trigger_boss_key(player, &ctx, self.parent_hwnd, self.config.system_tray_enabled);
                            }
                            self.boss_key_dialog.is_open = true;
                        }
                        if menu_actions.toggle_motion_interpolation {
                            self.show_main_menu = false;
                            self.motion_interpolation.is_open = true;
                        }
                        if menu_actions.toggle_color_lut {
                            self.show_main_menu = false;
                            self.color_lut_dialog.is_open = true;
                        }
                        if menu_actions.toggle_ai_audio {
                            self.show_main_menu = false;
                            self.ai_audio.is_open = true;
                        }
                        if menu_actions.toggle_loudness_radar {
                            self.show_main_menu = false;
                            self.loudness_radar.is_open = true;
                        }
                        if menu_actions.toggle_cinema_matte {
                            self.show_main_menu = false;
                            self.cinema_matte.is_open = true;
                        }
                        if menu_actions.toggle_motion_vector_inspector {
                            self.show_main_menu = false;
                            self.motion_vector_inspector.is_open = true;
                        }
                        if menu_actions.toggle_pitch_formant {
                            self.show_main_menu = false;
                            self.pitch_formant.is_open = true;
                        }
                        if menu_actions.toggle_peq {
                            self.show_main_menu = false;
                            self.show_peq_dialog = !self.show_peq_dialog;
                        }
                        if menu_actions.show_about {
                            self.show_main_menu = false;
                            self.show_about_dialog = true;
                        }
                        if menu_actions.toggle_record_dialog {
                            self.show_main_menu = false;
                            self.record_dialog.is_open = true;
                        }
                        if menu_actions.toggle_gif_maker {
                            self.show_main_menu = false;
                            self.gif_maker.is_open = true;
                        }
                        if menu_actions.toggle_device_capture {
                            self.show_main_menu = false;
                            self.device_capture.is_open = true;
                        }
                        if menu_actions.toggle_subtitle_lookup {
                            self.show_main_menu = false;
                            self.subtitle_lookup.is_open = true;
                            self.subtitle_lookup.set_default_query_if_empty(&stats.file_path);
                        }
                        if menu_actions.toggle_shader_studio {
                            self.show_main_menu = false;
                            self.shader_studio.is_open = true;
                        }
                        if menu_actions.toggle_broadcast {
                            self.show_main_menu = false;
                            self.broadcast_dialog.is_open = true;
                        }
                        if menu_actions.toggle_contact_sheet {
                            self.show_main_menu = false;
                            self.contact_sheet_dialog.is_open = true;
                        }
                        if menu_actions.toggle_jump_time {
                            self.show_main_menu = false;
                            self.show_jump_time_dialog = true;
                        }
                        if menu_actions.toggle_pip {
                            self.show_main_menu = false;
                            menu_toggle_pip = true;
                        }
                        if menu_actions.minimize_window {
                            self.show_main_menu = false;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        if menu_actions.maximize_window {
                            self.show_main_menu = false;
                            menu_toggle_maximize = true;
                        }

                        if menu_actions.take_screenshot {
                            self.show_main_menu = false;
                            if let Some(pic_dir) = dirs::picture_dir() {
                                let path = pic_dir.join(format!("VertexPlayer_{}.jpg", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
                                if let Some(p) = player_opt {
                                    p.take_screenshot(&path);
                                }
                                self.osd.show("📸 Snapshot saved to Pictures".to_string(), 1500);
                            }
                        }
                        if let Some(delta) = menu_actions.sub_sync_delta {
                            if let Some(p) = player_opt {
                                self.osd.show_sub_delay_change(p.stats().subtitle_delay, delta);
                            }
                        }
                        if let Some(delta) = menu_actions.audio_sync_delta {
                            if let Some(p) = player_opt {
                                let total_ms = (p.stats().audio_delay * 1000.0).round() as i64;
                                let delta_ms = (delta * 1000.0).round() as i64;
                                self.osd.show_audio_delay_change(total_ms, delta_ms);
                            }
                        }
                        if let Some(p) = menu_actions.play_path {
                            self.show_main_menu = false;
                            file_to_open = Some(p);
                        }
                        if menu_actions.toggle_sleep_timer {
                            self.show_main_menu = false;
                            self.show_sleep_timer_dialog = !self.show_sleep_timer_dialog;
                        }
                        if menu_actions.toggle_visualizer {
                            self.show_main_menu = false;
                            self.visualizer.toggle();
                            let state = if self.visualizer.is_visible { "ON" } else { "OFF" };
                            self.osd.show(format!("Visualizer Suite: {}", state), 1200);
                        }
                        if menu_actions.cycle_visualizer_mode {
                            self.show_main_menu = false;
                            self.visualizer.is_visible = true;
                            let mode = self.visualizer.cycle_mode();
                            self.osd.show(format!("Visualizer Mode: {}", mode.display_name()), 1200);
                        }
                        if let Some(mode) = menu_actions.set_visualizer_mode {
                            self.show_main_menu = false;
                            self.visualizer.mode = mode;
                            self.visualizer.is_visible = true;
                            self.osd.show(format!("Visualizer Mode: {}", mode.display_name()), 1200);
                        }
                        if menu_actions.check_updates {
                            self.show_main_menu = false;
                            self.show_update_dialog = true;
                            self.update_dialog.check_for_updates();
                        }
                        if menu_actions.toggle_surround_eq {
                            self.show_main_menu = false;
                            self.show_surround_eq_dialog = !self.show_surround_eq_dialog;
                        }
                        if menu_actions.toggle_debug_log {
                            self.show_main_menu = false;
                            self.show_debug_log_dialog = !self.show_debug_log_dialog;
                        }
                        if menu_actions.toggle_stats_for_nerds {
                            self.show_main_menu = false;
                            self.stats_for_nerds.toggle();
                        }
                        if menu_actions.toggle_shortcuts {
                            self.show_main_menu = false;
                            self.shortcuts_dialog.is_open = !self.shortcuts_dialog.is_open;
                        }

                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.show_main_menu = false;
                    }
                });
            });

            let main_menu_rect = area_resp.response.rect;
            if main_menu_rect.height() > 50.0 {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("vortex_context_menu_height"), main_menu_rect.height()));
            }
            self.active_popup_rects.push(main_menu_rect);

            if let Some((path, is_audio)) = pending_ext_record {
                self.record_external_media_file(&path, is_audio);
            }

            if menu_toggle_fullscreen {
                self.show_main_menu = false;
                self.toggle_fullscreen(&ctx);
            }
            if menu_toggle_maximize {
                self.toggle_maximize_window(&ctx);
            }
            if menu_exit_fullscreen {
                self.show_main_menu = false;
                self.set_fullscreen(&ctx, false);
            }
            if let Some(factor) = menu_resize_window_factor {
                self.show_main_menu = false;
                self.resize_window_to_preset(&ctx, factor, &stats);
            }
            if menu_center_window {
                self.show_main_menu = false;
                self.center_window_with_monitor_aspect_ratio(&ctx);
            }
            if menu_snap_aspect_ratio {
                self.show_main_menu = false;
                self.snap_window_to_video_aspect_ratio(&ctx);
            }
            if menu_toggle_playlist {
                self.toggle_playlist_unified(&ctx);
            }
            if menu_skip_intro {
                self.show_main_menu = false;
                self.skip_intro_or_op(&stats);
            }
            if menu_close_file {
                self.show_main_menu = false;
                self.close_current_media(&mut stats, &ctx);
                file_to_open = None;
            }
            if menu_toggle_pip {
                self.show_main_menu = false;
                self.toggle_pip(&ctx);
            }

            let latest_sub_rect: Option<Rect> = ctx.data(|d| d.get_temp(egui::Id::new("latest_active_submenu_rect"))).flatten();
            if let Some(sub_r) = latest_sub_rect {
                self.active_popup_rects.push(sub_r);
            }

            // Dismiss menu when clicking anywhere outside of the context menu and submenus (ignore the opening frame)
            let just_opened = self.menu_opened_frame >= self.frame_counter.saturating_sub(1);
            if !just_opened {
                if let Some(pos) = ctx.input(|i| {
                    if i.pointer.button_clicked(egui::PointerButton::Primary) || i.pointer.primary_clicked() {
                        i.pointer.latest_pos().or(i.pointer.hover_pos())
                    } else {
                        None
                    }
                }) {
                    let inside_main = main_menu_rect.contains(pos);
                    let inside_sub = latest_sub_rect.map(|r| r.contains(pos)).unwrap_or(false);
                    let inside_any_popup = self.active_popup_rects.iter().any(|r| r.contains(pos));
                    if !inside_main && !inside_sub && !inside_any_popup {
                        close_menu = true;
                    }
                }
            }

            if close_menu {
                self.show_main_menu = false;
                self.menu_position = None;
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("latest_active_submenu_rect"), None::<Rect>));
            }
        }

        if self.show_audio_channels_popup {
            let win_size = get_window_client_rect(&ctx).size();
            let raw_pos = self.audio_channels_popup_pos.unwrap_or(Pos2::new(win_size.x * 0.5, win_size.y - 60.0));
            let popup_w = 285.0;
            let popup_h = 300.0;

            let max_x = (win_size.x - popup_w - 8.0).max(8.0);
            let max_y = (win_size.y - popup_h - 8.0).max(34.0);
            let clamped_x = (raw_pos.x - popup_w * 0.5).clamp(8.0, max_x);
            let clamped_y = (raw_pos.y - popup_h - 8.0).clamp(34.0, max_y);
            let popup_pos = Pos2::new(clamped_x, clamped_y);
            self.active_popup_rects.push(Rect::from_min_size(popup_pos, Vec2::new(popup_w, popup_h)));

            let mut close_channels_popup = false;
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_channels_popup = true;
            }

            let area_resp = egui::Area::new(egui::Id::new("audio_channels_selector_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(popup_pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(crate::ui::theme::VortexTheme::current_skin().bg_panel)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(44, 48, 60)))
                        .corner_radius(CornerRadius::same(6))
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 28,
                            spread: 2,
                            color: Color32::from_black_alpha(210),
                        })
                        .inner_margin(Margin::symmetric(8, 8))
                        .show(ui, |ui| {
                            ui.set_width(popup_w - 16.0);
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);

                            // Header
                            ui.horizontal(|ui| {
                                let (icon_r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
                                Icons::draw_volume(ui.painter(), icon_r, VortexTheme::current_skin().accent_primary, false, 100.0);
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new("Audio Channel Configuration").size(11.5).color(Color32::WHITE).strong());
                            });
                            ui.add_space(2.0);
                            ui.separator();
                            ui.add_space(2.0);

                            let curr_ch = self.config.audio_channels.clone();
                            let is_same = curr_ch == "auto" || curr_ch == "auto-safe" || curr_ch.is_empty();

                            let btn = |ui: &mut egui::Ui, is_sel: bool, icon: &str, label: &str, subtext: &str| -> bool {
                                let w = ui.available_width();
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
                                let is_hovered = resp.hovered();

                                if is_sel {
                                    ui.painter().rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(32, 45, 68));
                                    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgb(55, 85, 140)), eframe::egui::StrokeKind::Inside);
                                } else if is_hovered {
                                    ui.painter().rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(26, 30, 42));
                                }

                                // Vector Radio Indicator
                                let radio_c = Pos2::new(rect.left() + 11.0, rect.center().y);
                                Icons::draw_radio(ui.painter(), radio_c, 4.8, is_sel, is_hovered, VortexTheme::current_skin().accent_primary);

                                // Icon
                                let mut text_x = rect.left() + 23.0;
                                if !icon.is_empty() {
                                    ui.painter().text(
                                        Pos2::new(text_x, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        icon,
                                        FontId::proportional(11.5),
                                        if is_sel { VortexTheme::current_skin().accent_primary } else if is_hovered { Color32::WHITE } else { Color32::from_rgb(160, 165, 185) },
                                    );
                                    text_x += 16.0;
                                }

                                // Label
                                let label_col = if is_sel {
                                    Color32::WHITE
                                } else if is_hovered {
                                    Color32::from_rgb(240, 242, 250)
                                } else {
                                    Color32::from_rgb(215, 218, 230)
                                };
                                ui.painter().text(
                                    Pos2::new(text_x, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    label,
                                    FontId::proportional(11.5),
                                    label_col,
                                );

                                // Subtext on right
                                if !subtext.is_empty() {
                                    ui.painter().text(
                                        Pos2::new(rect.right() - 6.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        subtext,
                                        FontId::proportional(10.5),
                                        if is_sel { Color32::from_rgb(175, 195, 235) } else { Color32::from_rgb(130, 136, 155) },
                                    );
                                }

                                resp.clicked()
                            };

                            let is_exclusive = self.config.wasapi_exclusive;
                            let excl_label = if cfg!(windows) { "WASAPI Exclusive" } else { "Linux Exclusive" };
                            if btn(ui, is_exclusive, "⚡", excl_label, if is_exclusive { "Bit-Perfect (ON)" } else { "Shared (OFF)" }) {
                                self.config.wasapi_exclusive = !self.config.wasapi_exclusive;
                                if let Ok(ref player) = self.player {
                                    player.set_wasapi_exclusive(self.config.wasapi_exclusive);
                                }
                            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                let msg = if self.config.wasapi_exclusive {
                                    if cfg!(windows) {
                                        "WASAPI Exclusive: ON (Bit-Perfect Direct Output)"
                                    } else {
                                        "Linux Exclusive Audio: ON (Bit-Perfect Direct Output)"
                                    }
                                } else {
                                    if cfg!(windows) {
                                        "WASAPI Exclusive: OFF (Windows Shared Mixer)"
                                    } else {
                                        "Linux Exclusive Audio: OFF (Shared PipeWire/Pulse Mixer)"
                                    }
                                };
                                self.osd.show(msg.to_string(), 1500);
                                close_channels_popup = true;
                            }
                            ui.add_space(1.0);
                            ui.separator();
                            ui.add_space(1.0);

                            if btn(ui, is_same, "⚡", "Same as input", "Source Passthrough") {
                                self.config.audio_channels = "auto".to_string();
                                if let Ok(ref player) = self.player {
                                    player.set_audio_channels("auto");
                                }
                            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                self.osd.show("Audio Channels: Same as Input (Auto Passthrough)".to_string(), 1500);
                                close_channels_popup = true;
                            }
                            ui.add_space(1.0);
                            ui.separator();
                            ui.add_space(1.0);

                            let ch_options = [
                                ("mono", "🔈", "1.0 Mono", "1 Channel"),
                                ("stereo", "🎧", "2.0 Stereo", "Default 2ch"),
                                ("2.1", "📻", "2.1 Stereo", "+ Subwoofer"),
                                ("4.0", "🎛️", "4.0 Quadraphonic", "4 Channels"),
                                ("5.1", "🎬", "5.1 Surround", "6 Channels"),
                                ("7.1", "🌌", "7.1 Surround", "8 Channels"),
                            ];
                            for (id, icon, label, sub) in ch_options {
                                let is_sel = curr_ch == id;
                                if btn(ui, is_sel, icon, label, sub) {
                                    self.config.audio_channels = id.to_string();
                                    if let Ok(ref player) = self.player {
                                        player.set_audio_channels(id);
                                    }
                                let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                    let msg = format!("Audio Channels: {}", label);
                                    self.osd.show(msg, 1500);
                                    close_channels_popup = true;
                                }
                            }
                            ui.add_space(1.0);
                            ui.separator();
                            ui.add_space(1.0);

                            let is_bs2b = curr_ch == "bs2b";
                            if btn(ui, is_bs2b, "🎧", "Virtual Headphone", "Bauer BS2B") {
                                self.config.audio_channels = "bs2b".to_string();
                                if let Ok(ref player) = self.player {
                                    player.set_audio_channels("bs2b");
                                }
                            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                self.osd.show("Audio Mode: Virtual Headphone (BS2B)".to_string(), 1500);
                                close_channels_popup = true;
                            }
                            let is_sofa = curr_ch == "sofalizer";
                            if btn(ui, is_sofa, "🌐", "Virtual 3D Surround", "HRTF Spatial") {
                                self.config.audio_channels = "sofalizer".to_string();
                                if let Ok(ref player) = self.player {
                                    player.set_audio_channels("sofalizer");
                                }
                            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                                self.osd.show("Audio Mode: Virtual 3D Surround (HRTF)".to_string(), 1500);
                                close_channels_popup = true;
                            }
                        });
                });

            let actual_rect = area_resp.response.rect;
            self.active_popup_rects.push(actual_rect);

            let just_opened = self.menu_opened_frame >= self.frame_counter.saturating_sub(1);
            if !just_opened && ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary) || i.pointer.button_clicked(egui::PointerButton::Secondary)) {
                if let Some(pos) = ctx.pointer_latest_pos().or_else(|| ctx.pointer_hover_pos()) {
                    if !actual_rect.contains(pos) {
                        close_channels_popup = true;
                    }
                }
            }

            if close_channels_popup {
                self.show_audio_channels_popup = false;
            }
        }

        if self.show_speed_popup {
            let win_size = get_window_client_rect(&ctx).size();
            let raw_pos = self.speed_popup_pos.unwrap_or(Pos2::new(win_size.x * 0.5, win_size.y - 60.0));
            let popup_w = 260.0;
            let popup_h = 390.0;

            let max_x = (win_size.x - popup_w - 8.0).max(8.0);
            let max_y = (win_size.y - popup_h - 8.0).max(34.0);
            let clamped_x = (raw_pos.x - popup_w * 0.5).clamp(8.0, max_x);
            let clamped_y = (raw_pos.y - popup_h - 8.0).clamp(34.0, max_y);
            let popup_pos = Pos2::new(clamped_x, clamped_y);
            self.active_popup_rects.push(Rect::from_min_size(popup_pos, Vec2::new(popup_w, popup_h)));

            let mut close_speed_popup = false;
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_speed_popup = true;
            }

            let area_resp = egui::Area::new(egui::Id::new("speed_selector_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(popup_pos)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(crate::ui::theme::VortexTheme::current_skin().bg_panel)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(44, 48, 60)))
                        .corner_radius(CornerRadius::same(6))
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 28,
                            spread: 2,
                            color: Color32::from_black_alpha(210),
                        })
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(popup_w - 20.0);
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);

                            // Header
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("⚡").color(VortexTheme::current_skin().accent_primary).size(13.0));
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new("Playback Speed").size(11.5).color(Color32::WHITE).strong());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let is_custom = (stats.speed - 1.0).abs() > 0.03;
                                    let badge_col = if is_custom { VortexTheme::current_skin().accent_primary } else { crate::ui::theme::VortexTheme::current_skin().text_secondary };
                                    ui.label(egui::RichText::new(format!("{:.2}x", stats.speed)).monospace().size(11.5).color(badge_col).strong());
                                });
                            });
                            ui.add_space(3.0);
                            ui.separator();
                            ui.add_space(3.0);

                            // Presets list
                            let speed_presets: &[(f64, &str, &str, &str)] = &[
                                (0.2, "0.2x", "🐌", "Slowest"),
                                (0.5, "0.5x", "🐢", "Half Speed"),
                                (0.75, "0.75x", "🔉", "Slower"),
                                (0.8, "0.8x", "🔉", "0.8x"),
                                (1.0, "1.0x", "⚡", "Normal Speed (Default)"),
                                (1.2, "1.2x", "⏩", "1.2x"),
                                (1.25, "1.25x", "⏩", "Faster"),
                                (1.5, "1.5x", "🚀", "1.5x Fast"),
                                (1.75, "1.75x", "🚀", "1.75x"),
                                (2.0, "2.0x", "🔥", "Double Speed"),
                                (3.0, "3.0x", "⚡", "Triple Speed"),
                                (4.0, "4.0x", "✨", "Max Speed (4.0x)"),
                            ];

                            let btn = |ui: &mut egui::Ui, is_sel: bool, icon: &str, label: &str, subtext: &str| -> bool {
                                let w = ui.available_width();
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
                                let is_hovered = resp.hovered();

                                if is_sel {
                                    ui.painter().rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(32, 45, 68));
                                    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgb(55, 85, 140)), eframe::egui::StrokeKind::Inside);
                                } else if is_hovered {
                                    ui.painter().rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(26, 30, 42));
                                }

                                // Vector Radio Indicator
                                let radio_c = Pos2::new(rect.left() + 10.0, rect.center().y);
                                Icons::draw_radio(ui.painter(), radio_c, 4.5, is_sel, is_hovered, VortexTheme::current_skin().accent_primary);

                                let mut text_x = rect.left() + 22.0;
                                if !icon.is_empty() {
                                    ui.painter().text(
                                        Pos2::new(text_x, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        icon,
                                        FontId::proportional(11.5),
                                        if is_sel { VortexTheme::current_skin().accent_primary } else if is_hovered { Color32::WHITE } else { Color32::from_rgb(160, 165, 185) },
                                    );
                                    text_x += 16.0;
                                }

                                let label_col = if is_sel {
                                    Color32::WHITE
                                } else if is_hovered {
                                    Color32::from_rgb(240, 242, 250)
                                } else {
                                    Color32::from_rgb(215, 218, 230)
                                };
                                ui.painter().text(
                                    Pos2::new(text_x, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    label,
                                    FontId::proportional(11.5),
                                    label_col,
                                );

                                if !subtext.is_empty() {
                                    ui.painter().text(
                                        Pos2::new(rect.right() - 6.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        subtext,
                                        FontId::proportional(10.5),
                                        if is_sel { Color32::from_rgb(175, 195, 235) } else { Color32::from_rgb(130, 136, 155) },
                                    );
                                }

                                resp.clicked()
                            };

                            for &(spd_val, label, icon, sub) in speed_presets {
                                let is_sel = (stats.speed - spd_val).abs() < 0.03;
                                if btn(ui, is_sel, icon, label, sub) {
                                    if let Ok(ref player) = self.player {
                                        player.set_speed(spd_val);
                                    }
                                    self.config.playback_speed = spd_val;
                                    let msg = format!("Playback Speed: {:.2}x", spd_val);
                                    self.osd.show(msg, 1200);
                                    close_speed_popup = true;
                                }
                            }

                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);

                            // Quick adjustment buttons row: [-0.1x] [↺ 1.0x] [+0.1x]
                            ui.horizontal(|ui| {
                                let btn_w = (ui.available_width() - 8.0) / 3.0;
                                if ui.add_sized([btn_w, 22.0], egui::Button::new("-0.1x")).clicked() {
                                    if let Ok(ref player) = self.player {
                                        let new_spd = (stats.speed - 0.1).clamp(0.1, 4.0);
                                        player.set_speed(new_spd);
                                        self.config.playback_speed = new_spd;
                                    }
                                }
                                let reset_text = egui::RichText::new("↺ 1.0x").color(if (stats.speed - 1.0).abs() > 0.03 { VortexTheme::current_skin().accent_primary } else { Color32::WHITE });
                                if ui.add_sized([btn_w, 22.0], egui::Button::new(reset_text)).on_hover_text("Reset to normal 1.0x speed").clicked() {
                                    if let Ok(ref player) = self.player {
                                        player.reset_speed();
                                        self.config.playback_speed = 1.0;
                                    }
                                    close_speed_popup = true;
                                }
                                if ui.add_sized([btn_w, 22.0], egui::Button::new("+0.1x")).clicked() {
                                    if let Ok(ref player) = self.player {
                                        let new_spd = (stats.speed + 0.1).clamp(0.1, 4.0);
                                        player.set_speed(new_spd);
                                        self.config.playback_speed = new_spd;
                                    }
                                }
                            });
                        });
                });

            let actual_rect = area_resp.response.rect;
            self.active_popup_rects.push(actual_rect);

            let just_opened = self.menu_opened_frame >= self.frame_counter.saturating_sub(1);
            if !just_opened && ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary) || i.pointer.button_clicked(egui::PointerButton::Secondary)) {
                if let Some(pos) = ctx.pointer_latest_pos().or_else(|| ctx.pointer_hover_pos()) {
                    if !actual_rect.contains(pos) {
                        close_speed_popup = true;
                    }
                }
            }

            if close_speed_popup {
                self.show_speed_popup = false;
            }
        }

        if self.show_control_panel {
            if let Ok(ref player) = self.player {
                if let Some(r) = self.control_panel.render(
                    &ctx,
                    &mut self.show_control_panel,
                    player,
                    &stats,
                    &mut self.config,
                    &mut self.bookmark_mgr,
                    &mut *self.playlist.lock().unwrap(),
                ) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        if self.show_preferences {
            let player_ref = self.player.as_ref().map(|p| &**p).ok();
            if let Some(r) = self.preferences_dialog.render(
                &ctx,
                &mut self.show_preferences,
                &mut self.config,
                player_ref,
            ) {
                self.active_popup_rects.push(r);
            }
        }

        if self.subtitle_convert_dialog.is_open {
            let player_ref = self.player.as_ref().map(|p| &**p).ok();
            let media_path = if stats.file_path.is_empty() {
                None
            } else {
                Some(std::path::Path::new(&stats.file_path))
            };
            if let Some(r) = self.subtitle_convert_dialog.render(
                &ctx,
                media_path,
                &stats,
                &self.subtitle_explorer.lines,
                player_ref,
            ) {
                self.active_popup_rects.push(r);
            }
            if let Some(pending) = self.subtitle_convert_dialog.pending_apply.take() {
                if let Ok(ref p) = self.player {
                    if pending.as_secondary {
                        Self::load_subtitle_file_into_player(p, &pending.path, true);
                        p.set_secondary_subtitle_pos(self.config.subtitle_secondary_pos);
                    } else {
                        p.set_secondary_subtitle_track(0);
                        Self::load_subtitle_file_into_player(p, &pending.path, false);
                    }
                    let fname = pending
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "converted.srt".to_string());
                    self.osd.show(format!("Loaded converted subtitle: {}", fname), 2200);
                }
                self.record_external_media_file(&pending.path, false);
            }
        }

        if self.ai_dub_dialog.is_open {
            let player_ref = self.player.as_ref().map(|p| &**p).ok();
            if let Some(r) = self.ai_dub_dialog.render(
                &ctx,
                &stats,
                &self.subtitle_explorer.lines,
                player_ref,
            ) {
                self.active_popup_rects.push(r);
            }
            if let Some(sub_path) = self.ai_dub_dialog.pending_load_sub.take() {
                if let Ok(ref p) = self.player {
                    p.set_secondary_subtitle_track(0);
                    Self::load_subtitle_file_into_player(p, &sub_path, false);
                    self.subtitle_explorer.load_file(&sub_path);
                    let fname = sub_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    self.osd.show(format!("Loaded AI Subtitle: {}", fname), 2200);
                }
                self.record_external_media_file(&sub_path, false);
            }
            if let Some(aud_path) = self.ai_dub_dialog.pending_load_audio.take() {
                if let Ok(ref p) = self.player {
                    let s = p.stats();
                    if !s.is_idle && s.video_width > 0 {
                        p.load_external_audio(&aud_path.to_string_lossy());
                        let fname = aud_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        self.osd.show(format!("Loaded AI Dubbed Audio: {}", fname), 2200);
                        self.record_external_media_file(&aud_path, true);
                    } else {
                        self.open_media_file(aud_path);
                    }
                }
            }
        }

        if self.show_bookmark_overlay {
            if let Ok(ref player) = self.player {
                if let Some(r) = BookmarkOverlay::render(
                    &ctx,
                    &mut self.show_bookmark_overlay,
                    player,
                    &stats,
                    &mut self.bookmark_mgr,
                ) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        if self.show_capture_dialog {
            if let Ok(ref player) = self.player {
                if let Some(r) = self.capture_dialog.render(
                    &ctx,
                    &mut self.show_capture_dialog,
                    &mut self.capture_config,
                    &mut self.burst_engine,
                    player,
                ) {
                    self.active_popup_rects.push(r);
                }
                if self.capture_dialog.open_contact_sheet {
                    self.capture_dialog.open_contact_sheet = false;
                    self.show_capture_dialog = false;
                    self.contact_sheet_dialog.is_open = true;
                }
            }
        }

        if self.burst_engine.is_running {
            if stats.is_idle || stats.is_paused {
                self.last_burst_capture_time = None;
            } else if let Ok(ref player) = self.player {
                let interval = std::time::Duration::from_secs_f64(self.capture_config.burst_interval_secs.max(0.5));
                let due = self.last_burst_capture_time
                    .map_or(true, |last| last.elapsed() >= interval);
                if due {
                    let _ = std::fs::create_dir_all(&self.capture_config.output_dir);
                    let ext = match self.capture_config.format {
                        crate::capture::CaptureFormat::Png => "png",
                        crate::capture::CaptureFormat::Jpeg => "jpg",
                        crate::capture::CaptureFormat::WebP => "webp",
                    };
                    let idx = self.burst_engine.frame_counter + 1;
                    let filename = format!("Burst_{}_{:04}.{}", chrono::Utc::now().format("%Y%m%d_%H%M%S"), idx, ext);
                    let out_path = self.capture_config.output_dir.join(filename);
                    player.take_screenshot(&out_path);
                    self.burst_engine.frame_counter = idx;
                    self.last_burst_capture_time = Some(std::time::Instant::now());
                    if idx >= self.capture_config.burst_count as u64 {
                        self.burst_engine.is_running = false;
                        self.toast.success(format!("Burst capture finished ({} frames)", idx));
                    }
                }
            }
        } else {
            self.last_burst_capture_time = None;
        }

        if self.show_stream_url_dialog {
            if let Ok(ref player) = self.player {
                if let Some(r) = self.stream_url_dialog.render(
                    &ctx,
                    &mut self.show_stream_url_dialog,
                    player,
                    &mut self.config,
                ) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        if let Some(r) = self.shortcuts_dialog.render(&ctx, &mut self.config) {
            self.active_popup_rects.push(r);
        }

        if self.show_mediainfo_dialog {
            self.mediainfo_dialog.render(&ctx, &mut self.show_mediainfo_dialog, &stats);
            if self.mediainfo_dialog.toggle_wasapi_exclusive {
                self.mediainfo_dialog.toggle_wasapi_exclusive = false;
                self.config.wasapi_exclusive = !self.config.wasapi_exclusive;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                if let Ok(ref player) = self.player {
                    player.set_wasapi_exclusive(self.config.wasapi_exclusive);
                }
                let msg = if self.config.wasapi_exclusive {
                    if cfg!(windows) {
                        "WASAPI Exclusive: ON (Bit-Perfect Direct Output)"
                    } else {
                        "Linux Exclusive Audio: ON (Bit-Perfect Direct Output)"
                    }
                } else {
                    if cfg!(windows) {
                        "WASAPI Exclusive: OFF (Windows Shared Mixer)"
                    } else {
                        "Linux Exclusive Audio: OFF (Shared PipeWire/Pulse Mixer)"
                    }
                };
                self.osd.show(msg.to_string(), 1500);
            }
        }

        if self.show_about_dialog {
            let mut close_about = false;
            crate::ui::native_window::show_native_window(
                &ctx,
                "vortex_about_window",
                "About VortexPlayer",
                eframe::egui::Vec2::new(460.0, 360.0),
                false,
                &mut self.show_about_dialog,
                |ui| {
                    ui.vertical_centered(|ui| {
                        let about_skin = VortexTheme::current_skin();
                        ui.add_space(8.0);
                        let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(50.0), Sense::hover());
                        Icons::draw_vertex_logo(ui.painter(), logo_rect.center(), 24.0);

                        ui.add_space(8.0);
                        ui.label(RichText::new(concat!("VortexPlayer v", env!("CARGO_PKG_VERSION"))).size(15.5).strong().color(about_skin.accent_primary));
                        ui.label(RichText::new("High-Quality Hardware Accelerated Media Player").size(11.5).color(about_skin.text_secondary));

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);

                        ui.label(RichText::new("Built with Rust, eframe/egui & libmpv").size(10.5).color(about_skin.text_primary));
                        ui.label(RichText::new("AV1 / HEVC 10-bit Hardware Decoding & HDR10/HLG").size(10.5).color(about_skin.text_muted));
                        ui.label(RichText::new("18-Band & 7.1 Surround EQ, ReplayGain & Audio DSP").size(10.5).color(about_skin.text_muted));
                        ui.label(RichText::new("14-Skin Theme Engine, Discord RPC, Tray & Shortcuts Studio").size(10.5).color(about_skin.text_muted));

                        ui.add_space(12.0);
                        if ui.button(RichText::new("  Close  ").size(11.5)).clicked() {
                            close_about = true;
                        }
                        ui.add_space(4.0);
                    });
                },
            );
            if close_about {
                self.show_about_dialog = false;
            }
        }

        if self.show_sleep_timer_dialog {
            if let Some(r) = self.sleep_timer_dialog.render(&ctx, &mut self.show_sleep_timer_dialog, &mut self.sleep_timer) {
                self.active_popup_rects.push(r);
            }
        }

        if self.show_update_dialog {
            if let Some(r) = self.update_dialog.render(&ctx, &mut self.show_update_dialog) {
                self.active_popup_rects.push(r);
            }
        }

        if self.show_mpv_missing_popup && self.player.is_err() {
            if let Some(r) = self.render_mpv_missing_popup(&ctx) {
                self.active_popup_rects.push(r);
            }
        }

        if self.show_surround_eq_dialog || self.preferences_dialog.open_floating_surround_eq {
            self.preferences_dialog.open_floating_surround_eq = false;
            self.show_surround_eq_dialog = true;
            if let Ok(ref player) = self.player {
                if let Some(r) = self.surround_eq_dialog.render(&ctx, &mut self.show_surround_eq_dialog, &mut self.config.surround_eq, player) {
                    self.active_popup_rects.push(r);
                }
            }
        }

        // =========================================================================
        // DETACHED PLAYLIST WINDOW (In-App Floating Window)
        // =========================================================================
        if self.show_playlist && self.config.playlist_detached {
            let mut close_detached = false;
            let mut detach_toggle = false;
            let mut pin_toggle = false;
            let mut show_pl = self.show_playlist;
            let is_pinned = self.config.playlist_pinned;
            let active_path = stats.file_path.clone();

            egui::Window::new("📑 Playlist")
                .id(egui::Id::new("vortex_detached_playlist_window"))
                .open(&mut show_pl)
                .default_pos(ctx.content_rect().center())
                .pivot(egui::Align2::CENTER_CENTER)
                .default_size([380.0, 620.0])
                .min_size([280.0, 360.0])
                .resizable(true)
                .collapsible(false)
                .vscroll(false)
                .constrain(true)
                .order(egui::Order::Foreground)
                .frame(
                    egui::Frame::new()
                        .fill(VortexTheme::current_skin().bg_panel)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(45, 52, 70)))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(6))
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 24,
                            spread: 2,
                            color: Color32::from_black_alpha(200),
                        }),
                )
                .show(&ctx, |ui| {
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        close_detached = true;
                    }

                    // Handle files dragged and dropped into Playlist window
                    let dropped = ui.ctx().input(|i| i.raw.dropped_files.clone());
                    if !dropped.is_empty() {
                        let mut paths = Vec::new();
                        for d in dropped {
                            let p = d.path().to_path_buf();
                            if !p.as_os_str().is_empty() && scanner::is_media_file(&p) {
                                paths.push(p);
                            }
                        }
                        if !paths.is_empty() {
                            let new_last = {
                                let mut pl = self.playlist_lock();
                                pl.add_items(paths);
                                pl.items.iter().map(|i| i.path.to_string_lossy().to_string()).collect()
                            };
                            self.config.last_playlist = new_last;
                            let (snap, rev) = self.config.snapshot();
                            std::thread::spawn(move || {
                                let _ = snap.save_snapshot(rev);
                            });
                        }
                    }

                    let pl_actions = PlaylistPanel::render(
                            ui,
                            &mut *self.playlist.lock().unwrap(),
                            Some(&active_path),
                            true,
                            is_pinned,
                            &mut self.drawer_tab,
                            &stats,
                            &self.bookmark_mgr,
                            &self.subtitle_explorer.lines,
                            &mut self.drawer_browser_dir,
                            &mut self.drawer_browser_search,
                            &mut self.drawer_sub_search,
                            self.config.restore_last_playlist,
                        );
                        self.handle_playlist_actions(
                            &ctx,
                            pl_actions,
                            &stats,
                            &mut file_to_open,
                            true,
                            &mut detach_toggle,
                            &mut pin_toggle,
                            &mut close_detached,
                        );
                    });

            if close_detached || !show_pl {
                self.show_playlist = false;
            }
            if detach_toggle {
                self.config.playlist_detached = false;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                self.toast.info("Playlist: Docked (Sidebar)");
                // Expand window by sidebar width since we're going floating -> docked
                if !self.is_fullscreen {
                    let is_max = is_window_maximized_or_workarea(self.parent_hwnd, &ctx);
                    if !is_max {
                        if let Some(cur) = ctx.input(|i| i.viewport().inner_rect) {
                            let max_w = ctx
                                .input(|i| i.viewport().monitor_size)
                                .map(|m| (m.x - 16.0).max(640.0))
                                .unwrap_or(3840.0);
                            let new_w = (cur.width() + 330.0).min(max_w);
                            let cur_h = cur.height();
                            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(new_w, cur_h)));
                            #[cfg(windows)]
                            if self.parent_hwnd != 0 {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOMOVE, SWP_NOZORDER, SWP_FRAMECHANGED, SWP_SHOWWINDOW};
                                let ppp = ctx.pixels_per_point().max(0.1);
                                let pw = (new_w * ppp).round() as i32;
                                let ph = (cur_h * ppp).round() as i32;
                                unsafe {
                                    SetWindowPos(self.parent_hwnd as _, 0 as _, 0, 0, pw, ph, SWP_NOMOVE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW);
                                }
                            }
                        }
                    }
                }
            }
            if pin_toggle {
                self.config.playlist_pinned = !self.config.playlist_pinned;
            let (snap, rev) = self.config.snapshot();
            std::thread::spawn(move || {
                let _ = snap.save_snapshot(rev);
            });
                let msg = if self.config.playlist_pinned { "Playlist: Pinned Always on Top" } else { "Playlist: Unpinned" };
                self.toast.info(msg);
            }
        }

        // Apply any pending restored audio / subtitle tracks once demuxer populates tracks for the target file
        if let Ok(ref player) = self.player {
            if let Some((ref target_path, aid)) = self.pending_audio_track {
                if crate::engine::player::canonical_media_key(&stats.file_path) == crate::engine::player::canonical_media_key(target_path) && !stats.audio_tracks.is_empty() {
                    if stats.selected_audio_track != aid {
                        player.set_audio_track(aid);
                    }
                    self.pending_audio_track = None;
                }
            }
            if let Some((ref target_path, sid)) = self.pending_subtitle_track {
                if crate::engine::player::canonical_media_key(&stats.file_path) == crate::engine::player::canonical_media_key(target_path) && !stats.subtitle_tracks.is_empty() {
                    if stats.selected_subtitle_track != sid {
                        player.set_subtitle_track(sid);
                    }
                    self.pending_subtitle_track = None;
                }
            }
            // Subtitles that were switched off for this file stay off.
            if let Some(ref target_path) = self.pending_subtitle_off.clone() {
                if crate::engine::player::canonical_media_key(&stats.file_path) == crate::engine::player::canonical_media_key(target_path) && !stats.subtitle_tracks.is_empty() {
                    if stats.selected_subtitle_track != 0 {
                        player.set_property_string("sid", "no");
                    }
                    self.pending_subtitle_off = None;
                }
            }

            // Apply smart track priority selection once when a file has no explicit per-file track override
            if !stats.file_path.is_empty()
                && self.last_priority_track_path != stats.file_path
                && (!stats.audio_tracks.is_empty() || !stats.subtitle_tracks.is_empty())
            {
                self.last_priority_track_path = stats.file_path.clone();
                let pfc = self.config.get_per_file(&stats.file_path);
                let has_saved_audio = pfc.and_then(|p| p.audio_track_id).is_some();
                let has_saved_sub = pfc.map_or(false, |p| p.subtitle_track_id.is_some() || p.subtitles_disabled == Some(true));
                self.track_priority = crate::engine::TrackPriorityConfig::from_config(&self.config);
                if !has_saved_audio {
                    if let Some(best_aid) = self.track_priority.select_best_audio_track(&stats.audio_tracks) {
                        if best_aid != stats.selected_audio_track {
                            player.set_audio_track(best_aid);
                        }
                    }
                }
                if !has_saved_sub {
                    if let Some(best_sid) = self.track_priority.select_best_subtitle_track(&stats.subtitle_tracks) {
                        if best_sid != stats.selected_subtitle_track {
                            player.set_subtitle_track(best_sid);
                        }
                    }
                }
            }
        }

        // =========================================================================
        // 6. PROCESS FILE / FOLDER OPENS
        // =========================================================================
        if self.media_closed_this_frame {
            file_to_open = None;
            self.media_closed_this_frame = false;
        }
        if let Some(path) = file_to_open {
            self.open_media_file(path);
        }
        if let Some(folder) = folder_to_open {
            self.open_folder(folder);
        }

        if toggle_pip_requested {
            self.toggle_pip(&ctx);
        }

        // Smart Zero-GPU Power Management:
        // - When Minimized: Deep sleep (1000ms), dropping GPU usage & wattage to true 0.0W
        // - When in Background / Not on top: Throttles to 100ms (10 FPS)
        // - When Active / On Top playing: 30 FPS (33ms) fluid timeline
        // - When User Interacting (mouse moving, dragging): 60 FPS (16ms)
        // - When Paused / Idle: 500ms sleep
        #[cfg(windows)]
        let is_minimized = crate::platform::is_hidden_in_tray()
            || (self.parent_hwnd != 0 && unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::IsIconic(self.parent_hwnd as _) != 0
            })
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        #[cfg(not(windows))]
        let is_minimized = crate::platform::is_hidden_in_tray()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false));

        if self.config.system_tray_enabled {
            let next_tip = if !stats.title.is_empty() && !stats.is_idle {
                format!("VortexPlayer - {}", stats.title)
            } else {
                "VortexPlayer".to_string()
            };
            if self.last_tray_tooltip != next_tip {
                self.last_tray_tooltip = next_tip.clone();
                crate::platform::update_tray_tooltip(&next_tip);
            }
        }

        #[cfg(windows)]
        let is_foreground = (self.parent_hwnd != 0 && unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == (self.parent_hwnd as _)
        }) || ctx.input(|i| i.viewport().focused.unwrap_or(true));
        #[cfg(not(windows))]
        let is_foreground = ctx.input(|i| i.viewport().focused.unwrap_or(true));

        let has_dialog_open = self.show_playlist
            || self.show_control_panel
            || self.show_preferences
            || self.show_main_menu
            || self.show_mediainfo_dialog
            || self.show_about_dialog
            || self.show_stream_url_dialog
            || self.show_bookmark_overlay
            || self.show_peq_dialog
            || self.show_library_view
            || self.show_jump_time_dialog
            || self.stereo_3d_dialog.is_open
            || self.karaoke_studio.is_open
            || self.subtitle_studio.is_open
            || self.screen_capture.is_open
            || self.iptv_guide.is_open
            || self.logo_watermark.is_open
            || self.disc_nav.is_open
            || self.web_remote.is_open
            || self.zoom_magnifier.is_open
            || self.radio_directory.is_open
            || self.damaged_file_repair.is_open
            || self.binaural_crossfeed.is_open
            || self.video_wall_matrix.is_open
            || self.chapter_marker_dialog.is_open
            || self.audio_compressor.is_open
            || self.video_crop.is_open
            || self.goto_frame.is_open
            || self.playback_history.is_open
            || self.deinterlace_dialog.is_open
            || self.ab_repeat_dialog.is_open
            || self.boss_key_dialog.is_open
            || self.motion_interpolation.is_open
            || self.color_lut_dialog.is_open
            || self.ai_audio.is_open
            || self.loudness_radar.is_open
            || self.cinema_matte.is_open
            || self.motion_vector_inspector.is_open
            || self.pitch_formant.is_open
            || self.bookmark_studio.is_open
            || self.subtitle_explorer.is_open
            || self.file_navigator.is_open
            || self.network_browser.is_open
            || self.record_dialog.is_open
            || self.contact_sheet_dialog.is_open
            || self.gif_maker.is_open
            || self.device_capture.is_open
            || self.subtitle_lookup.is_open
            || self.subtitle_lookup.hud_open
            || self.shader_studio.is_open
            || self.broadcast_dialog.is_open
            || self.auto_skip_dialog.is_open
            || self.ai_dub_dialog.is_open
            || self.subtitle_convert_dialog.is_open
            || self.show_sleep_timer_dialog
            || self.show_update_dialog
            || self.show_surround_eq_dialog
            || self.show_capture_dialog
            || self.shortcuts_dialog.is_open
            || self.stats_for_nerds.is_open
            || self.show_debug_log_dialog
            || (self.show_mpv_missing_popup && self.player.is_err());

        // ── Ultra Low-Power Vortex-Grade Frame Pacing & Wattage Management ──
        let has_osd_animating = (self.osd.message.is_some() && std::time::Instant::now() < self.osd.expires_at)
            || self.osd.center_indicator.is_some()
            || !self.toast.toasts.is_empty();

        let is_pointer_active = ctx.input(|i| {
            i.pointer.is_moving()
                || i.pointer.any_down()
                || i.pointer.any_pressed()
                || i.pointer.any_released()
                || i.smooth_scroll_delta != Vec2::ZERO
        });
        let has_recent_mouse = self.last_mouse_activity.elapsed().as_millis() < 2000;
        let is_hovering_controls = if !self.is_fullscreen {
            mouse_pos.map_or(false, |p| p.y < 45.0 || p.y > screen_h - 75.0 || (self.show_playlist && p.x > screen_w - 340.0))
        } else {
            self.is_bottom_hovered || self.is_top_hovered
        };
        let is_active_ui = is_pointer_active 
            || has_recent_mouse 
            || is_hovering_controls 
            || has_osd_animating 
            || has_dialog_open 
            || self.osd.show_media_info 
            || self.show_control_panel 
            || self.show_main_menu
            || self.show_audio_channels_popup
            || self.show_speed_popup;

        let repaint_for_fps = |fps: u32| {
            std::time::Duration::from_secs_f32(1.0 / fps.max(1) as f32)
        };

        if is_minimized {
            if !self.config.zero_gpu_minimized {
                ctx.request_repaint_after(repaint_for_fps(self.config.fps_background.max(10)));
            } else if !stats.is_paused && !stats.is_idle {
                // Playback completion wakes us immediately through the mpv EOF callback.
                // Do not continuously render a minimized viewport just to poll the queue.
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs(1));
            }
        } else if is_active_ui {
            // Full interaction budget for silky-smooth responsive controls at native display refresh rate
            ctx.request_repaint();
        } else if !stats.is_paused && !stats.is_idle {
            // mpv's render update callback requests a repaint for every new video
            // frame. Rely on that instead of re-running the whole UI at the display
            // refresh rate: a 24 fps video was previously driving 144 full-UI frames
            // per second, burning a whole CPU core and causing multi-hundred-ms
            // message-loop stalls. The timer is only a low-rate safety net for the
            // clock/progress UI in case the callback is ever missed.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else {
            // Foreground idle / paused controls: keep smooth at 30 FPS without high wattage
            let idle_delay = if is_foreground {
                std::time::Duration::from_millis(33)
            } else {
                repaint_for_fps(self.config.fps_background)
            };
            ctx.request_repaint_after(idle_delay);
        }

        #[cfg(windows)]
        if self.parent_hwnd != 0 {
            let ppp = ctx.pixels_per_point();
            let is_song_playback = MusicBackgroundView::is_song(&stats);
            let is_active_video = !stats.is_idle && !stats.file_path.is_empty() && !is_song_playback;
            let clip = if is_active_video {
                let r = self.last_video_rect;
                Some([
                    (r.min.x * ppp).round() as i32,
                    (r.min.y * ppp).round() as i32,
                    (r.max.x * ppp).round() as i32,
                    (r.max.y * ppp).round() as i32,
                ])
            } else {
                None
            };
            self.taskbar.set_thumbnail_clip(self.parent_hwnd, clip);
        }

        let is_max_state = is_window_maximized_or_workarea(self.parent_hwnd, &ctx);
        if !self.is_fullscreen && !is_max_state {
            let client_r = get_window_client_rect(&ctx);
            let border_painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("window_outer_border")));
            border_painter.rect_stroke(
                client_r,
                CornerRadius::ZERO,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 32)),
                egui::StrokeKind::Inside,
            );
        }
        static LAST_FRAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
        if LAST_FRAME.swap(false, std::sync::atomic::Ordering::Relaxed) {
            crate::log_step("34. VortexApp::ui frame 1 finished successfully!");
        }
    }

    fn on_exit(&mut self, gl: std::option::Option<&eframe::glow::Context>) {
        crate::log_step("35. VortexApp on_exit called!");
        crate::platform::remove_tray();
        if let Some(gl) = gl {
            if let Ok(mut surface) = self.video_surface.lock() {
                surface.destroy_all(gl);
            }
            if let Ok(ref player) = self.player {
                player.destroy_render_context();
            }
        }
        self.save_current_playback_state();
        let _ = self.config.save();
    }

}

impl Drop for VortexApp {
    fn drop(&mut self) {
        crate::platform::remove_tray();
    }
}

impl VortexApp {
    /// Initialize `Player` and apply persisted `AppConfig` playback settings.
    fn init_player(config: &AppConfig, ctx: &egui::Context) -> Result<Arc<Player>, String> {
        let p = Player::new_with_options(
            &config.hardware_decoding,
            config.cache_demuxer_mb,
            config.cache_demuxer_sec,
        )
        .map(Arc::new)?;

        crate::log_step("6b. Player::new succeeded");
        p.set_volume(config.volume);
        p.set_audio_device(&config.audio_device);
        p.set_hwdec(&config.hardware_decoding);
        p.set_audio_channels(&config.audio_channels);
        p.set_audio_normalize(config.audio_normalize);
        #[cfg(windows)]
        p.set_wasapi_exclusive(config.wasapi_exclusive);
        p.set_aspect_ratio(&config.aspect_ratio);
        p.set_video_align_y(&config.video_align_y);
        p.set_video_brightness(config.video_brightness - 100.0);
        p.set_video_contrast(config.video_contrast - 100.0);
        p.set_video_saturation(config.video_saturation - 100.0);
        p.set_video_hue(config.video_hue);
        p.set_video_gamma(config.video_gamma - 100.0);
        p.apply_all_subtitle_settings(config);
        p.set_hdr_tone_mapping(&config.hdr_tone_mapping);
        p.set_hdr_compute_peak(config.hdr_compute_peak);
        p.set_hdr_colorspace_hint(config.hdr_target_colorspace_hint);
        p.set_dither_depth(&config.dither_depth);
        p.set_gamut_mapping(&config.gamut_mapping_mode);
        p.apply_shaders(&config.shaders);
        p.set_property_string("deband", if config.video_deband { "yes" } else { "no" });
        if config.video_deband || config.video_flip_horizontal || config.video_flip_vertical || config.lut_file.as_deref().is_some_and(|s| !s.is_empty()) {
            let mut fx = crate::engine::VideoEffectsConfig::default();
            fx.deband = config.video_deband;
            fx.flip_horizontal = config.video_flip_horizontal;
            fx.flip_vertical = config.video_flip_vertical;
            fx.lut_file = config.lut_file.clone();
            p.set_video_filter(&fx.build_video_filter_string());
        }
        p.set_replaygain(&config.replaygain_mode, config.replaygain_preamp);
        p.apply_ytdl_options(config);
        p.set_speed(config.playback_speed);
        p.set_framedrop(&config.framedrop_mode);
        p.set_equalizer(config.eq_enabled, &config.eq_bands);
        let bg_ctx = ctx.clone();
        p.set_on_eof(move || {
            bg_ctx.request_repaint();
        });
        let _ = p.ensure_render_context(ctx);
        Ok(p)
    }

    fn render_mpv_missing_popup(&mut self, ctx: &egui::Context) -> Option<Rect> {
        let mut should_retry = false;
        let mut is_downloading = false;
        let mut progress = 0.0_f32;
        let mut status = String::new();
        let mut dl_error: Option<String> = None;

        if let Ok(mut dl) = self.mpv_download.lock() {
            if dl.done_ok {
                dl.done_ok = false;
                should_retry = true;
            }
            is_downloading = dl.is_downloading;
            progress = dl.progress_frac;
            status = dl.status.clone();
            dl_error = dl.error.clone();
        }

        if is_downloading {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }

        if should_retry {
            match Self::init_player(&self.config, ctx) {
                Ok(p) => {
                    self.player = Ok(p);
                    self.show_mpv_missing_popup = false;
                    self.toast.info("libmpv installed and playback engine initialized.");
                    return None;
                }
                Err(e) => {
                    if let Ok(mut dl) = self.mpv_download.lock() {
                        dl.error = Some(format!("libmpv installed, but initialization failed: {}", e));
                    }
                }
            }
        }

        let init_err = match &self.player {
            Err(e) => e.clone(),
            Ok(_) => return None,
        };

        #[cfg_attr(all(unix, not(target_os = "macos")), allow(unused_mut))]
        let mut start_download = false;
        let mut manual_retry = false;
        let mut dismiss = false;

        let resp = egui::Window::new("libmpv Runtime Missing")
            .id(egui::Id::new("mpv_missing_modal"))
            .fixed_size([480.0, 290.0])
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(
                    RichText::new("VortexPlayer requires libmpv to decode and play media.")
                        .strong()
                        .size(14.5),
                );
                ui.label(
                    RichText::new(format!("Details: {}", init_err))
                        .small()
                        .color(Color32::from_rgb(180, 185, 200)),
                );

                ui.separator();

                #[cfg(windows)]
                ui.label(
                    "Click below to automatically download libmpv-2.dll from shinchiro/mpv-winbuild-cmake and install it for VortexPlayer.",
                );
                #[cfg(target_os = "macos")]
                ui.label(
                    "Click below to install mpv via Homebrew (brew install mpv).",
                );
                #[cfg(all(unix, not(target_os = "macos")))]
                ui.label(
                    "Install libmpv via your package manager (e.g. sudo apt install libmpv-dev / sudo pacman -S mpv / sudo dnf install mpv-libs-devel), then click Retry.",
                );

                if is_downloading {
                    ui.add(
                        egui::ProgressBar::new(progress.clamp(0.0, 1.0))
                            .show_percentage()
                            .animate(true),
                    );
                }

                if !status.is_empty() {
                    ui.label(RichText::new(&status).small().color(Color32::from_rgb(140, 210, 255)));
                }

                if let Some(ref err) = dl_error {
                    ui.label(RichText::new(err).small().color(Color32::from_rgb(255, 110, 110)));
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    #[cfg(any(windows, target_os = "macos"))]
                    {
                        let btn_text = if is_downloading {
                            "Downloading..."
                        } else {
                            "Download & Install libmpv Now"
                        };
                        if ui
                            .add_enabled(!is_downloading, egui::Button::new(btn_text))
                            .clicked()
                        {
                            start_download = true;
                        }
                    }

                    if ui
                        .add_enabled(!is_downloading, egui::Button::new("Retry"))
                        .clicked()
                    {
                        manual_retry = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Continue Without Engine").clicked() {
                            dismiss = true;
                        }
                    });
                });
            });

        if start_download {
            self.start_mpv_download();
        }
        if manual_retry {
            match Self::init_player(&self.config, ctx) {
                Ok(p) => {
                    self.player = Ok(p);
                    self.show_mpv_missing_popup = false;
                    self.toast.info("Playback engine initialized.");
                }
                Err(e) => {
                    if let Ok(mut dl) = self.mpv_download.lock() {
                        dl.error = Some(e);
                    }
                }
            }
        }
        if dismiss {
            self.show_mpv_missing_popup = false;
        }

        resp.map(|r| r.response.rect)
    }

    fn start_mpv_download(&self) {
        let state = Arc::clone(&self.mpv_download);
        {
            let mut dl = match state.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            if dl.is_downloading {
                return;
            }
            dl.is_downloading = true;
            dl.progress_frac = 0.0;
            dl.error = None;
            dl.done_ok = false;
            dl.status = "Preparing libmpv download...".to_string();
        }

        std::thread::spawn(move || {
            let res = download_and_install_libmpv(&state);
            if let Ok(mut dl) = state.lock() {
                dl.is_downloading = false;
                match res {
                    Ok(()) => {
                        dl.progress_frac = 1.0;
                        dl.status = "libmpv installed! Initializing playback engine...".to_string();
                        dl.done_ok = true;
                    }
                    Err(e) => {
                        dl.error = Some(e);
                    }
                }
            }
        });
    }
}

#[cfg(windows)]
fn download_and_install_libmpv(state: &Arc<Mutex<MpvDownloadState>>) -> Result<(), String> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    if let Ok(mut dl) = state.lock() {
        dl.status = "Querying latest libmpv release on GitHub...".to_string();
        dl.progress_frac = 0.05;
    }

    let api_resp = ureq::get("https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest")
        .header("User-Agent", "VortexPlayer-Updater")
        .call()
        .map_err(|e| format!("Failed to reach GitHub API: {}", e))?;

    let json: serde_json::Value = api_resp
        .into_body()
        .read_json()
        .map_err(|e| format!("Invalid GitHub API response: {}", e))?;

    let assets = json["assets"]
        .as_array()
        .ok_or_else(|| "Release assets missing in GitHub response.".to_string())?;

    let asset_url = assets
        .iter()
        .find_map(|a| {
            let name = a["name"].as_str()?;
            if !name.ends_with(".7z") {
                return None;
            }
            let matched = if cfg!(target_arch = "aarch64") {
                name.contains("mpv-dev-aarch64-") || name.contains("aarch64")
            } else {
                name.contains("mpv-dev-x86_64-") && !name.contains("-v3-")
            };
            if matched {
                a["browser_download_url"].as_str().map(String::from)
            } else {
                None
            }
        })
        .or_else(|| {
            assets.iter().find_map(|a| {
                let name = a["name"].as_str()?;
                if name.ends_with(".7z") && name.contains("mpv-dev-x86_64-v3-") {
                    a["browser_download_url"].as_str().map(String::from)
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| "Could not find a matching mpv-dev .7z asset.".to_string())?;

    let temp_dir = std::env::temp_dir().join("vortex_mpv_dl");
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Failed to create temp directory: {}", e))?;
    let archive_path = temp_dir.join("mpv-dev.7z");

    let mut dl_resp = ureq::get(&asset_url)
        .header("User-Agent", "VortexPlayer-Updater")
        .call()
        .map_err(|e| format!("Failed to download libmpv archive: {}", e))?;

    let total_bytes: u64 = dl_resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut reader = dl_resp.body_mut().as_reader();
    let mut out_file = std::fs::File::create(&archive_path)
        .map_err(|e| format!("Failed to create temp archive: {}", e))?;

    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Download read error: {}", e))?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut out_file, &buf[..n])
            .map_err(|e| format!("Failed to write archive: {}", e))?;
        downloaded += n as u64;
        if let Ok(mut dl) = state.lock() {
            if total_bytes > 0 {
                dl.progress_frac = 0.05 + 0.80 * (downloaded as f32 / total_bytes as f32);
                dl.status = format!(
                    "Downloading libmpv... ({:.1} / {:.1} MB)",
                    downloaded as f64 / 1_048_576.0,
                    total_bytes as f64 / 1_048_576.0
                );
            } else {
                dl.status = format!(
                    "Downloading libmpv... ({:.1} MB)",
                    downloaded as f64 / 1_048_576.0
                );
            }
        }
    }
    drop(out_file);

    if let Ok(mut dl) = state.lock() {
        dl.progress_frac = 0.88;
        dl.status = "Extracting libmpv-2.dll...".to_string();
    }

    let extract_dir = temp_dir.join("extracted");
    std::fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Failed to create extract directory: {}", e))?;

    let seven_zip = ["7z", r"C:\Program Files\7-Zip\7z.exe", r"C:\Program Files (x86)\7-Zip\7z.exe"]
        .into_iter()
        .find(|p| {
            std::process::Command::new(p)
                .arg("--help")
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .is_ok()
        });

    let extracted = if let Some(sz) = seven_zip {
        std::process::Command::new(sz)
            .args([
                "e",
                "-y",
                &format!("-o{}", extract_dir.display()),
                &archive_path.to_string_lossy(),
                "*mpv-2.dll",
                "-r",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else {
        std::process::Command::new("tar.exe")
            .args([
                "-xf",
                &archive_path.to_string_lossy(),
                "-C",
                &extract_dir.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };

    if !extracted {
        let _ = std::fs::remove_dir_all(&temp_dir);
        return Err("Failed to extract libmpv archive (neither 7z nor tar.exe succeeded).".to_string());
    }

    let found_dll = find_mpv_dll_in_dir(&extract_dir)
        .ok_or_else(|| "libmpv-2.dll was not found inside the downloaded archive.".to_string())?;

    let mut install_targets: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            install_targets.push(dir.join("libmpv-2.dll"));
        }
    }
    if let Some(local_data) = dirs::data_local_dir() {
        install_targets.push(local_data.join("VortexPlayer").join("libmpv-2.dll"));
    }

    let mut installed = false;
    let mut last_err = String::new();
    for target in install_targets {
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::copy(&found_dll, &target) {
            Ok(_) => {
                installed = true;
                break;
            }
            Err(e) => {
                last_err = format!("{} ({})", target.display(), e);
            }
        }
    }

    let _ = std::fs::remove_dir_all(&temp_dir);

    if installed {
        Ok(())
    } else {
        Err(format!("Failed to install libmpv-2.dll: {}", last_err))
    }
}

#[cfg(windows)]
fn find_mpv_dll_in_dir(dir: &std::path::Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_mpv_dll_in_dir(&path) {
                return Some(found);
            }
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.eq_ignore_ascii_case("libmpv-2.dll") || name.eq_ignore_ascii_case("mpv-2.dll") {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn download_and_install_libmpv(state: &Arc<Mutex<MpvDownloadState>>) -> Result<(), String> {
    if let Ok(mut dl) = state.lock() {
        dl.status = "Running brew install mpv...".to_string();
        dl.progress_frac = 0.25;
    }

    let brew_candidates: [&str; 3] = if cfg!(target_arch = "aarch64") {
        ["/opt/homebrew/bin/brew", "/usr/local/bin/brew", "brew"]
    } else {
        ["/usr/local/bin/brew", "/opt/homebrew/bin/brew", "brew"]
    };
    let brew = brew_candidates
        .into_iter()
        .find(|p| std::process::Command::new(p).arg("--version").output().is_ok())
        .ok_or_else(|| "Homebrew not found. Install Homebrew from https://brew.sh and run: brew install mpv".to_string())?;

    let out = std::process::Command::new(brew)
        .env("HOMEBREW_NO_AUTO_UPDATE", "1")
        .args(["install", "mpv"])
        .output()
        .map_err(|e| format!("Failed to launch brew: {}", e))?;

    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        Err(format!("brew install mpv failed: {}", stderr.trim()))
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn download_and_install_libmpv(_state: &Arc<Mutex<MpvDownloadState>>) -> Result<(), String> {
    Err("Automatic install is not available on Linux. Install libmpv via your distro package manager and click Retry.".to_string())
}

// ── Native Win32 child window helpers (legacy, retained for reference) ────
#[allow(dead_code)]
#[cfg(windows)]
fn native_monitor_physical_size(hwnd: isize) -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    if hwnd == 0 {
        return None;
    }
    unsafe {
        let h_mon = MonitorFromWindow(hwnd as HWND, MONITOR_DEFAULTTONEAREST);
        if h_mon.is_null() {
            return None;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dwFlags: 0,
        };
        if GetMonitorInfoW(h_mon, &mut mi) != 0 {
            let w = mi.rcMonitor.right - mi.rcMonitor.left;
            let h = mi.rcMonitor.bottom - mi.rcMonitor.top;
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        None
    }
}

#[allow(dead_code)]
#[cfg(windows)]
fn native_client_physical_size(hwnd: isize) -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;

    if hwnd == 0 {
        return None;
    }

    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let ok = unsafe { GetClientRect(hwnd as _, &mut rect) } != 0;
    if ok && rect.right > rect.left && rect.bottom > rect.top {
        Some((rect.right - rect.left, rect.bottom - rect.top))
    } else {
        None
    }
}

#[allow(dead_code)]
#[cfg(windows)]
unsafe extern "system" fn video_host_wndproc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_MOUSEMOVE
        | WM_LBUTTONDOWN
        | WM_LBUTTONUP
        | WM_RBUTTONDOWN
        | WM_RBUTTONUP
        | WM_LBUTTONDBLCLK
        | WM_MOUSEWHEEL
        | WM_MBUTTONDOWN
        | WM_MBUTTONUP => {
            let parent = unsafe { GetParent(hwnd) };
            if !parent.is_null() {
                unsafe {
                    PostMessageW(parent, msg, wparam, lparam);
                }
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP => {
            let parent = unsafe { GetParent(hwnd) };
            if !parent.is_null() {
                unsafe {
                    PostMessageW(parent, msg, wparam, lparam);
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[allow(dead_code)]
#[cfg(windows)]
fn create_child_video_window(parent_hwnd: isize) -> isize {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    static REGISTER: std::sync::Once = std::sync::Once::new();
    let class_name: Vec<u16> = "VertexPlayer_VideoHost_Class\0".encode_utf16().collect();

    REGISTER.call_once(|| unsafe {
        let hinstance = GetModuleHandleW(null());
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(video_host_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);
    });

    unsafe {
        let child = CreateWindowExW(
            0,
            class_name.as_ptr(),
            null(),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
            0,
            0,
            1920,
            1080,
            parent_hwnd as _,
            null_mut(),
            GetModuleHandleW(null()),
            null_mut(),
        );
        child as isize
    }
}

#[allow(dead_code)]
#[cfg(windows)]
static LAST_CHILD_GEOM: std::sync::Mutex<(isize, i32, i32, i32, i32, bool, Vec<(i32, i32, i32, i32)>)> =
    std::sync::Mutex::new((0, -1, -1, -1, -1, false, Vec::new()));

#[allow(dead_code)]
#[cfg(windows)]
pub fn reset_child_geom_cache() {
    if let Ok(mut geom_guard) = LAST_CHILD_GEOM.lock() {
        *geom_guard = (0, -1, -1, -1, -1, false, Vec::new());
    }
}
#[allow(dead_code)]
#[cfg(not(windows))]
pub fn reset_child_geom_cache() {}

#[allow(dead_code)]
#[cfg(windows)]
fn update_child_window_geometry(
    child_hwnd: isize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    is_visible: bool,
    exclusion_rects: &[Rect],
    ppp: f32,
) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    unsafe {
        if w <= 0 || h <= 0 || !is_visible {
            ShowWindow(child_hwnd as _, SW_HIDE);
            return;
        }

        let raw_exclusions: Vec<(i32, i32, i32, i32)> = exclusion_rects
            .iter()
            .map(|r| {
                (
                    (r.min.x * ppp).floor() as i32,
                    (r.min.y * ppp).floor() as i32,
                    (r.width() * ppp).ceil() as i32,
                    (r.height() * ppp).ceil() as i32,
                )
            })
            .collect();

        if let Ok(mut geom_guard) = LAST_CHILD_GEOM.lock() {
            if *geom_guard == (child_hwnd, x, y, w, h, is_visible, raw_exclusions.clone()) {
                return;
            }
            *geom_guard = (child_hwnd, x, y, w, h, is_visible, raw_exclusions.clone());
        }

        SetWindowPos(
            child_hwnd as _,
            0 as _, // HWND_TOP
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        BringWindowToTop(child_hwnd as HWND);

        let mut valid_holes: Vec<(i32, i32, i32, i32)> = Vec::new();
        for &(rx, ry, rw, rh) in &raw_exclusions {
            let ox1 = rx.max(x);
            let oy1 = ry.max(y);
            let ox2 = (rx + rw).min(x + w);
            let oy2 = if (ry + rh) >= (y + h - 15) {
                y + h
            } else {
                (ry + rh).min(y + h)
            };
            if ox2 > ox1 && oy2 > oy1 {
                valid_holes.push((ox1 - x, oy1 - y, ox2 - x, oy2 - y));
            }
        }

        let is_fs = IS_NATIVE_FULLSCREEN.load(std::sync::atomic::Ordering::Relaxed);
        static HAD_CUSTOM_RGN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if is_fs || valid_holes.is_empty() {
            // Restore full unclipped window only if a custom region was actually previously set
            if HAD_CUSTOM_RGN.swap(false, std::sync::atomic::Ordering::Relaxed) {
                SetWindowRgn(child_hwnd as HWND, 0 as _, 1);
            }
        } else {
            let full_rgn = CreateRectRgn(0, 0, w, h);
            if !full_rgn.is_null() {
                for (hx1, hy1, hx2, hy2) in valid_holes {
                    let hole_rgn = CreateRectRgn(hx1, hy1, hx2, hy2);
                    if !hole_rgn.is_null() {
                        CombineRgn(full_rgn, full_rgn, hole_rgn, RGN_DIFF as i32);
                        DeleteObject(hole_rgn as _);
                    }
                }
                // SetWindowRgn takes ownership of full_rgn only on success
                if SetWindowRgn(child_hwnd as HWND, full_rgn, 1) == 0 {
                    DeleteObject(full_rgn as _);
                } else {
                    HAD_CUSTOM_RGN.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct XRectangle {
    x: i16,
    y: i16,
    width: u16,
    height: u16,
}

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct X11Host {
    display: *mut std::ffi::c_void,
    x_create_simple_window: unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, u32, u32, u32, u64, u64) -> u64,
    x_map_window: unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32,
    x_unmap_window: unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32,
    x_move_resize_window: unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, u32, u32) -> i32,
    x_lower_window: unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32,
    x_flush: unsafe extern "C" fn(*mut std::ffi::c_void) -> i32,
    x_shape_combine_rectangles: Option<unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, i32, *const std::ffi::c_void, i32, i32, i32)>,
}

#[cfg(target_os = "linux")]
unsafe impl Send for X11Host {}
#[cfg(target_os = "linux")]
unsafe impl Sync for X11Host {}

#[cfg(target_os = "linux")]
#[allow(dead_code)]
static X11_HOST: std::sync::Mutex<Option<X11Host>> = std::sync::Mutex::new(None);
#[cfg(target_os = "linux")]
#[allow(dead_code)]
static LAST_X11_CHILD_GEOM: std::sync::Mutex<(isize, i32, i32, i32, i32, bool, Vec<(i32, i32, i32, i32)>)> = std::sync::Mutex::new((0, -1, -1, -1, -1, false, Vec::new()));

#[cfg(target_os = "linux")]
#[allow(dead_code)]
fn create_child_video_window(parent_hwnd: isize) -> isize {
    let mut host_guard = X11_HOST.lock().unwrap_or_else(|e| e.into_inner());
    if host_guard.is_none() {
        let lib_paths = [
            "libX11.so.6",
            "libX11.so",
            "/lib/x86_64-linux-gnu/libX11.so.6",
            "/usr/lib/x86_64-linux-gnu/libX11.so.6",
        ];
        let mut shape_combine = None;
        let lib_ext_paths = [
            "libXext.so.6",
            "libXext.so",
            "/lib/x86_64-linux-gnu/libXext.so.6",
            "/usr/lib/x86_64-linux-gnu/libXext.so.6",
        ];
        for path in lib_ext_paths {
            if let Ok(lib) = unsafe { libloading::Library::new(path) } {
                let lib = Box::leak(Box::new(lib));
                if let Ok(sym) = unsafe { lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, i32, *const std::ffi::c_void, i32, i32, i32)>(b"XShapeCombineRectangles\0") } {
                    shape_combine = Some(*sym);
                    break;
                }
            }
        }

        for path in lib_paths {
            if let Ok(lib) = unsafe { libloading::Library::new(path) } {
                let lib = Box::leak(Box::new(lib));
                if let (Ok(open_dsp), Ok(create_win), Ok(map_win), Ok(unmap_win), Ok(move_win), Ok(lower_win), Ok(flush_win)) = unsafe { (
                    lib.get::<unsafe extern "C" fn(*const std::os::raw::c_char) -> *mut std::ffi::c_void>(b"XOpenDisplay\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, u32, u32, u32, u64, u64) -> u64>(b"XCreateSimpleWindow\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32>(b"XMapWindow\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32>(b"XUnmapWindow\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64, i32, i32, u32, u32) -> i32>(b"XMoveResizeWindow\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void, u64) -> i32>(b"XLowerWindow\0"),
                    lib.get::<unsafe extern "C" fn(*mut std::ffi::c_void) -> i32>(b"XFlush\0"),
                ) } {
                    let display = unsafe { open_dsp(std::ptr::null()) };
                    if !display.is_null() {
                        *host_guard = Some(X11Host {
                            display,
                            x_create_simple_window: *create_win,
                            x_map_window: *map_win,
                            x_unmap_window: *unmap_win,
                            x_move_resize_window: *move_win,
                            x_lower_window: *lower_win,
                            x_flush: *flush_win,
                            x_shape_combine_rectangles: shape_combine,
                        });
                        break;
                    }
                }
            }
        }
    }

    if let Some(host) = *host_guard {
        unsafe {
            let child = (host.x_create_simple_window)(host.display, parent_hwnd as u64, 0, 32, 1920, 1080, 0, 0, 0);
            if child != 0 {
                (host.x_map_window)(host.display, child);
                (host.x_lower_window)(host.display, child);
                // Make child window transparent to all mouse input so egui on parent window receives all cursor & clicks
                if let Some(shape_fn) = host.x_shape_combine_rectangles {
                    shape_fn(host.display, child, 2 /* ShapeInput */, 0, 0, std::ptr::null(), 0, 0 /* ShapeSet */, 0 /* Unsorted */);
                }
                (host.x_flush)(host.display);
                return child as isize;
            }
        }
    }
    0
}

#[cfg(target_os = "linux")]
#[allow(dead_code)]
fn update_child_window_geometry(
    child_hwnd: isize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    is_visible: bool,
    exclusion_rects: &[Rect],
    ppp: f32,
) {
    let raw_exclusions: Vec<(i32, i32, i32, i32)> = exclusion_rects
        .iter()
        .map(|r| {
            (
                (r.min.x * ppp).round() as i32,
                (r.min.y * ppp).round() as i32,
                (r.width() * ppp).round() as i32,
                (r.height() * ppp).round() as i32,
            )
        })
        .collect();

    if let Ok(mut geom_guard) = LAST_X11_CHILD_GEOM.lock() {
        if *geom_guard == (child_hwnd, x, y, w, h, is_visible, raw_exclusions.clone()) {
            return;
        }
        *geom_guard = (child_hwnd, x, y, w, h, is_visible, raw_exclusions.clone());
    }

    let host_guard = X11_HOST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(host) = *host_guard {
        unsafe {
            if is_visible && w > 0 && h > 0 {
                (host.x_move_resize_window)(host.display, child_hwnd as u64, x, y, w as u32, h as u32);
                (host.x_map_window)(host.display, child_hwnd as u64);
                (host.x_lower_window)(host.display, child_hwnd as u64);

                if let Some(shape_fn) = host.x_shape_combine_rectangles {
                    // 1. Reset visible shape to full video window bounds
                    let full_rect = XRectangle {
                        x: 0,
                        y: 0,
                        width: w.clamp(1, 32767) as u16,
                        height: h.clamp(1, 32767) as u16,
                    };
                    shape_fn(
                        host.display,
                        child_hwnd as u64,
                        0, /* ShapeBounding */
                        0,
                        0,
                        &full_rect as *const _ as *const _,
                        1,
                        0, /* ShapeSet */
                        0, /* Unsorted */
                    );

                    // 2. Punch cutout holes for any open popups / context menus so egui draws on top
                    for &(rx, ry, rw, rh) in &raw_exclusions {
                        let ox1 = rx.max(x);
                        let oy1 = ry.max(y);
                        let ox2 = (rx + rw).min(x + w);
                        let oy2 = (ry + rh).min(y + h);
                        if ox2 > ox1 && oy2 > oy1 {
                            let hole = XRectangle {
                                x: (ox1 - x) as i16,
                                y: (oy1 - y) as i16,
                                width: (ox2 - ox1) as u16,
                                height: (oy2 - oy1) as u16,
                            };
                            shape_fn(
                                host.display,
                                child_hwnd as u64,
                                0, /* ShapeBounding */
                                0,
                                0,
                                &hole as *const _ as *const _,
                                1,
                                3, /* ShapeSubtract */
                                0, /* Unsorted */
                            );
                        }
                    }

                    // 3. Make child window transparent to mouse input so egui on parent receives clicks
                    shape_fn(
                        host.display,
                        child_hwnd as u64,
                        2, /* ShapeInput */
                        0,
                        0,
                        std::ptr::null(),
                        0,
                        0, /* ShapeSet */
                        0, /* Unsorted */
                    );
                }
                (host.x_flush)(host.display);
            } else {
                (host.x_unmap_window)(host.display, child_hwnd as u64);
                (host.x_flush)(host.display);
            }
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
#[allow(dead_code)]
fn create_child_video_window(_parent_hwnd: isize) -> isize {
    0
}

#[cfg(not(any(windows, target_os = "linux")))]
#[allow(dead_code)]
fn update_child_window_geometry(
    _child_hwnd: isize,
    _x: i32,
    _y: i32,
    _w: i32,
    _h: i32,
    _is_visible: bool,
    _exclusion_rects: &[Rect],
    _ppp: f32,
) {}




#[cfg(windows)]
static IS_NATIVE_FULLSCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(windows)]
static PRE_FULLSCREEN_RECT: std::sync::Mutex<windows_sys::Win32::Foundation::RECT> =
    std::sync::Mutex::new(windows_sys::Win32::Foundation::RECT { left: 100, top: 80, right: 1100, bottom: 700 });
#[cfg(windows)]
static PRE_FULLSCREEN_WAS_WORKAREA: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(windows)]
pub fn set_native_fullscreen(
    hwnd: isize,
    _child_hwnd: isize,
    fullscreen: bool,
    was_maximized_or_workarea: bool,
    saved_rect: Option<windows_sys::Win32::Foundation::RECT>,
    always_on_top: bool,
) {
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = hwnd as HWND;
        if hwnd.is_null() { return; }
        crate::platform::set_native_fullscreen_state(fullscreen);
        IS_NATIVE_FULLSCREEN.store(fullscreen, std::sync::atomic::Ordering::Relaxed);

        let h_monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut monitor_info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dwFlags: 0,
        };
        GetMonitorInfoW(h_monitor, &mut monitor_info);

        let rc_mon = monitor_info.rcMonitor;
        let mon_w = rc_mon.right - rc_mon.left;
        let mon_h = rc_mon.bottom - rc_mon.top;

        let rc_work = monitor_info.rcWork;
        let work_w = rc_work.right - rc_work.left;
        let work_h = rc_work.bottom - rc_work.top;

        if fullscreen {
            let mut cur_rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let mut is_workarea = was_maximized_or_workarea;
            if GetWindowRect(hwnd, &mut cur_rc) != 0 {
                let cw = cur_rc.right - cur_rc.left;
                let ch = cur_rc.bottom - cur_rc.top;
                if cw >= work_w - 24 && ch >= work_h - 24 {
                    is_workarea = true;
                }
                if cw >= 200 && ch >= 100 {
                    if let Ok(mut lock) = PRE_FULLSCREEN_RECT.lock() {
                        *lock = cur_rc;
                    }
                }
            }
            if let Some(r) = saved_rect {
                let rw = r.right - r.left;
                let rh = r.bottom - r.top;
                if rw >= work_w - 24 && rh >= work_h - 24 {
                    is_workarea = true;
                }
                if rw >= 200 && rh >= 100 {
                    if let Ok(mut lock) = PRE_FULLSCREEN_RECT.lock() {
                        *lock = r;
                    }
                }
            }
            PRE_FULLSCREEN_WAS_WORKAREA.store(is_workarea, std::sync::atomic::Ordering::SeqCst);

            // Retain WS_THICKFRAME to avoid DWM hardware DirectFlip / MPO mode switch.
            // Hardware DirectFlip bypasses DWM compositing (pushing Windows volume flyouts,
            // CapsLock indicators, and notifications behind the video) and causes a 1-frame
            // display scanout black flash. Keeping WS_THICKFRAME preserves DWM compositing
            // while our subclass proc eliminates all borders via WM_NCCALCSIZE and WM_NCHITTEST.
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let fs_style = (style & !(WS_CAPTION | WS_BORDER | WS_MAXIMIZE)) | WS_POPUP | WS_THICKFRAME;
            SetWindowLongW(hwnd, GWL_STYLE, fs_style as i32);

            // Do NOT mark as an exclusive fullscreen surface to the Shell.
            // Calling MarkFullscreenWindow(TRUE) commands the Shell to suppress the taskbar
            // and fights with DWM when the user presses the Windows Key or adjusts volume,
            // triggering an exclusive DirectFlip mode switch and a 1-frame black flash.
            crate::platform::mark_fullscreen_window(hwnd as isize, false);
            crate::platform::apply_fullscreen_border_suppression(hwnd as _);

            // Respect Always-on-Top setting: standard fullscreen uses HWND_NOTOPMOST (-2)
            // so that Windows Volume/Media OSD, brightness sliders, and system notifications
            // render on top of fullscreen video (matching VLC, MPC-HC, mpv behavior).
            // HWND_TOPMOST (-1) is only used when the user explicitly enabled Always on Top.
            let z_order = if always_on_top { -1 as isize as HWND } else { -2 as isize as HWND };

            // Size +1 pixel taller than the monitor (invisible 1px extends off the bottom).
            // This prevents Windows DWM from matching exact rcMonitor dimensions and promoting
            // the window to DirectFlip / Independent Flip hardware scanout bypass.
            // Keeping DWM in standard composed mode ensures that pressing the Windows key,
            // opening the Start Menu / Taskbar, and Windows volume / media OSDs appear
            // 100% smoothly with ZERO black flash!
            let fs_h = mon_h + 1;

            SetWindowPos(
                hwnd,
                z_order,
                rc_mon.left,
                rc_mon.top,
                mon_w,
                fs_h,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
            );
            SetForegroundWindow(hwnd);
            crate::platform::apply_fullscreen_border_suppression(hwnd as _);
        } else {
            // Leaving fullscreen: synchronously notify Windows Explorer taskbar
            crate::platform::mark_fullscreen_window(hwnd as isize, false);

            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let win_style = (style & !(WS_POPUP | WS_MAXIMIZE)) | WS_THICKFRAME;
            SetWindowLongW(hwnd, GWL_STYLE, win_style as i32);

            crate::platform::apply_border_suppression(hwnd as _);

            // Return to normal desktop Z-order (HWND_NOTOPMOST) unless user enabled always_on_top
            let z_order = if always_on_top { -1 as isize as HWND } else { -2 as isize as HWND };

            let was_workarea = was_maximized_or_workarea || PRE_FULLSCREEN_WAS_WORKAREA.load(std::sync::atomic::Ordering::SeqCst);
            let fallback_lock = PRE_FULLSCREEN_RECT.lock().map(|l| *l).unwrap_or(RECT { left: 0, top: 0, right: 0, bottom: 0 });
            let cand = saved_rect.unwrap_or(fallback_lock);
            let cand_w = cand.right - cand.left;
            let cand_h = cand.bottom - cand.top;

            let (target_left, target_top, target_w, target_h) = if was_workarea || (cand_w >= work_w - 24 && cand_h >= work_h - 24) {
                // Exact windowed full screen (work area, with taskbar 100% visible and interactive)
                (rc_work.left, rc_work.top, work_w, work_h)
            } else if cand_w >= 320 && cand_h >= 200 {
                // Restore previous floating window position and size
                let left = cand.left.clamp(rc_work.left - 50, rc_work.right - 100);
                let top = cand.top.clamp(rc_work.top, rc_work.bottom - 100);
                let w = cand_w.min(work_w);
                let h = cand_h.min(work_h);
                (left, top, w, h)
            } else {
                // Sane, clean 75% work area window centered on monitor
                let def_w = (work_w as f32 * 0.75).round().min(1280.0) as i32;
                let def_h = (def_w as f32 * (9.0 / 16.0)).round().min((work_h as f32 * 0.85).round()) as i32;
                let l = rc_work.left + (work_w - def_w) / 2;
                let t = rc_work.top + (work_h - def_h) / 2;
                (l, t, def_w, def_h)
            };

            SetWindowPos(
                hwnd,
                z_order,
                target_left,
                target_top,
                target_w,
                target_h,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
            );
            crate::platform::apply_border_suppression(hwnd as _);
        }
    }
}
#[cfg(not(windows))]
#[allow(dead_code)]
pub fn set_native_fullscreen(_hwnd: isize, _child_hwnd: isize, _fullscreen: bool, _is_maximized: bool, _saved_rect: Option<()>, _always_on_top: bool) {}

#[cfg(windows)]
pub fn set_native_always_on_top(hwnd: isize, always_on_top: bool) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = hwnd as HWND;
        if hwnd.is_null() { return; }
        let z_order = if always_on_top { -1 as isize as HWND } else { -2 as isize as HWND };
        SetWindowPos(hwnd, z_order, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}
#[cfg(not(windows))]
#[allow(dead_code)]
pub fn set_native_always_on_top(_hwnd: isize, _always_on_top: bool) {}

#[cfg(windows)]
static PRE_PIP_RECT: std::sync::Mutex<windows_sys::Win32::Foundation::RECT> =
    std::sync::Mutex::new(windows_sys::Win32::Foundation::RECT { left: 100, top: 80, right: 1100, bottom: 700 });

#[cfg(windows)]
pub fn set_native_pip(hwnd: isize, enable: bool) {
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = hwnd as HWND;
        if hwnd.is_null() { return; }
        if enable {
            let mut cur_rc = RECT { left: 100, top: 80, right: 1100, bottom: 700 };
            GetWindowRect(hwnd, &mut cur_rc);
            if let Ok(mut lock) = PRE_PIP_RECT.lock() {
                *lock = cur_rc;
            }
            let mut monitor_info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
                dwFlags: 0,
            };
            let h_monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(h_monitor, &mut monitor_info);
            let w = 460;
            let h = 260;
            let x = monitor_info.rcWork.right - w - 24;
            let y = monitor_info.rcWork.bottom - h - 24;
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_SHOWWINDOW | SWP_FRAMECHANGED);
        } else {
            let rc = PRE_PIP_RECT.lock().map(|l| *l).unwrap_or(windows_sys::Win32::Foundation::RECT { left: 100, top: 80, right: 1100, bottom: 700 });
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                rc.left,
                rc.top,
                (rc.right - rc.left).max(640),
                (rc.bottom - rc.top).max(400),
                SWP_SHOWWINDOW | SWP_FRAMECHANGED,
            );
        }
    }
}
#[cfg(not(windows))]
#[allow(dead_code)]
pub fn set_native_pip(_hwnd: isize, _enable: bool) {}

#[cfg(windows)]
fn enable_native_borderless_resizing(parent_hwnd: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = parent_hwnd as HWND;
        crate::platform::attach_subclass(parent_hwnd);

        // Do not pass SWP_SHOWWINDOW or call ShowWindow here: the window stays hidden
        // until frame 1 (titlebar + canvas + control bar) has finished painting.
        SetWindowPos(hwnd, 0 as _, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE);
        crate::platform::apply_border_suppression(hwnd);
        crate::log_step("trace: native borderless styles applied while hidden");
    }
}


#[cfg(not(windows))]
fn enable_native_borderless_resizing(_parent_hwnd: isize) {}

/// Whether the requested media has demonstrably started playing.
///
/// A load only counts as real once libmpv is decoding the file we asked for:
/// the reported path has to match, playback must not be idle or already
/// finished, and the file has to show progress. Everything else - a corrupt
/// file, a missing file, a stalled load - must never be recorded as recently
/// played.
fn load_has_started(
    file_path: &str,
    expected: &str,
    is_idle: bool,
    eof_reached: bool,
    duration: f64,
    time_pos: f64,
) -> bool {
    !is_idle
        && !file_path.is_empty()
        && crate::engine::player::canonical_media_key(file_path)
            == crate::engine::player::canonical_media_key(expected)
        && !eof_reached
        && (duration > 0.0 || time_pos > 0.0)
}

#[cfg(test)]
mod tests {
    use super::load_has_started;

    #[test]
    fn load_counts_as_started_only_for_the_requested_file_with_progress() {
        // Playing the requested file: duration known, or position advanced.
        assert!(load_has_started("a.mp4", "a.mp4", false, false, 10.0, 0.0));
        assert!(load_has_started("a.mp4", "a.mp4", false, false, 0.0, 1.5));

        // Stale stats from the previously playing file.
        assert!(!load_has_started("b.mp4", "a.mp4", false, false, 10.0, 1.0));
        // Idle (libmpv gave up) or already at EOF.
        assert!(!load_has_started("a.mp4", "a.mp4", true, false, 10.0, 1.0));
        assert!(!load_has_started("a.mp4", "a.mp4", false, true, 10.0, 1.0));
        // Opened but not decoding yet: no duration and no progress.
        assert!(!load_has_started("a.mp4", "a.mp4", false, false, 0.0, 0.0));
        // Nothing loaded at all.
        assert!(!load_has_started("", "a.mp4", false, false, 10.0, 1.0));
    }
}
