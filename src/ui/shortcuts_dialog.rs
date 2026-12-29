use super::theme::VortexTheme;
use crate::config::AppConfig;
use eframe::egui::{self, Color32, CornerRadius, Key, RichText, Stroke, Vec2};

#[derive(Debug, Clone, Copy)]
pub struct ShortcutDef {
    pub id: &'static str,
    pub category: &'static str,
    pub label: &'static str,
    pub default_key: &'static str,
}

pub const SHORTCUT_DEFS: &[ShortcutDef] = &[
    ShortcutDef { id: "play_pause", category: "Playback", label: "Play / Pause (hold Space = 2x)", default_key: "Space" },
    ShortcutDef { id: "prev_track", category: "Playback", label: "Previous Track", default_key: "PageUp" },
    ShortcutDef { id: "next_track", category: "Playback", label: "Next Track", default_key: "PageDown" },
    ShortcutDef { id: "playlist_shuffle", category: "Playback", label: "Shuffle Playlist", default_key: "Shift+S" },
    ShortcutDef { id: "close_file", category: "Playback", label: "Close Current Media / Stop", default_key: "Ctrl+W" },
    ShortcutDef { id: "seek_back", category: "Seeking & Speed", label: "Seek Backward", default_key: "ArrowLeft" },
    ShortcutDef { id: "seek_fwd", category: "Seeking & Speed", label: "Seek Forward", default_key: "ArrowRight" },
    ShortcutDef { id: "seek_back_long", category: "Seeking & Speed", label: "Seek Backward 60s", default_key: "Shift+ArrowLeft" },
    ShortcutDef { id: "seek_fwd_long", category: "Seeking & Speed", label: "Seek Forward 60s", default_key: "Shift+ArrowRight" },
    ShortcutDef { id: "speed_down", category: "Seeking & Speed", label: "Decrease Speed (-0.1x)", default_key: "X" },
    ShortcutDef { id: "speed_up", category: "Seeking & Speed", label: "Increase Speed (+0.1x)", default_key: "C" },
    ShortcutDef { id: "speed_reset", category: "Seeking & Speed", label: "Reset Speed (1.0x)", default_key: "Z" },
    ShortcutDef { id: "skip_intro", category: "Seeking & Speed", label: "Skip Intro / Opening", default_key: "S" },
    ShortcutDef { id: "volume_up", category: "Audio & Subtitles", label: "Volume Up (+5%)", default_key: "ArrowUp" },
    ShortcutDef { id: "volume_down", category: "Audio & Subtitles", label: "Volume Down (-5%)", default_key: "ArrowDown" },
    ShortcutDef { id: "toggle_mute", category: "Audio & Subtitles", label: "Mute / Unmute", default_key: "M" },
    ShortcutDef { id: "cycle_audio", category: "Audio & Subtitles", label: "Cycle Audio Stream", default_key: "Alt+A" },
    ShortcutDef { id: "toggle_subtitles", category: "Audio & Subtitles", label: "Toggle Subtitles On/Off", default_key: "Ctrl+H" },
    ShortcutDef { id: "sub_delay_faster", category: "Audio & Subtitles", label: "Subtitle Delay -0.5s", default_key: "Period" },
    ShortcutDef { id: "sub_delay_slower", category: "Audio & Subtitles", label: "Subtitle Delay +0.5s", default_key: "Comma" },
    ShortcutDef { id: "sub_delay_reset", category: "Audio & Subtitles", label: "Reset Subtitle Delay", default_key: "Slash" },
    ShortcutDef { id: "sub_word_hud", category: "Audio & Subtitles", label: "Subtitle Word Lookup HUD", default_key: "Shift+W" },
    ShortcutDef { id: "sub_lookup", category: "Audio & Subtitles", label: "Subtitle Search / Translate Studio", default_key: "Ctrl+Shift+O" },
    ShortcutDef { id: "toggle_fullscreen", category: "Window & Panels", label: "Toggle Fullscreen", default_key: "F11" },
    ShortcutDef { id: "toggle_pip", category: "Window & Panels", label: "Picture-in-Picture (PiP)", default_key: "Alt+P" },
    ShortcutDef { id: "toggle_playlist", category: "Window & Panels", label: "Toggle Playlist Sidebar", default_key: "F8" },
    ShortcutDef { id: "toggle_control_panel", category: "Window & Panels", label: "Toggle Control Panel", default_key: "F6" },
    ShortcutDef { id: "toggle_preferences", category: "Window & Panels", label: "Open Preferences Studio", default_key: "F5" },
    ShortcutDef { id: "toggle_library", category: "Window & Panels", label: "Media Library Browser", default_key: "F12" },
    ShortcutDef { id: "stats_for_nerds", category: "Window & Panels", label: "Stats for Nerds (Telemetry)", default_key: "Ctrl+T" },
    ShortcutDef { id: "open_file", category: "Files & Tools", label: "Open Media File...", default_key: "Ctrl+O" },
    ShortcutDef { id: "open_folder", category: "Files & Tools", label: "Open Folder...", default_key: "Ctrl+F" },
    ShortcutDef { id: "open_url", category: "Files & Tools", label: "Open Stream URL...", default_key: "Ctrl+U" },
    ShortcutDef { id: "take_screenshot", category: "Files & Tools", label: "Take Quick Screenshot", default_key: "Ctrl+E" },
    ShortcutDef { id: "add_bookmark", category: "Files & Tools", label: "Add Timestamp Bookmark", default_key: "P" },
    ShortcutDef { id: "next_bookmark", category: "Files & Tools", label: "Jump to Next Bookmark", default_key: "B" },
    ShortcutDef { id: "prev_bookmark", category: "Files & Tools", label: "Jump to Previous Bookmark", default_key: "Shift+B" },
    ShortcutDef { id: "shortcuts_help", category: "Files & Tools", label: "Keyboard Shortcuts & Cheat Sheet", default_key: "F2" },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedKeyCombo {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: Key,
}

impl ParsedKeyCombo {
    pub fn parse(spec: &str) -> Option<Self> {
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut main_key: Option<Key> = None;

        for part in trimmed.split('+').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "shift" => shift = true,
                "alt" => alt = true,
                key_name => {
                    main_key = parse_key_name(key_name);
                }
            }
        }

        main_key.map(|key| Self { ctrl, shift, alt, key })
    }

    pub fn format_combo(ctrl: bool, shift: bool, alt: bool, key: Key) -> String {
        let mut parts: Vec<String> = Vec::new();
        if ctrl {
            parts.push("Ctrl".to_string());
        }
        if shift {
            parts.push("Shift".to_string());
        }
        if alt {
            parts.push("Alt".to_string());
        }
        parts.push(key_display_name(key));
        parts.join("+")
    }

    pub fn matches_input(&self, input: &egui::InputState) -> bool {
        let ctrl_held = input.modifiers.ctrl || input.modifiers.command;
        ctrl_held == self.ctrl
            && input.modifiers.shift == self.shift
            && input.modifiers.alt == self.alt
            && input.key_pressed(self.key)
    }
}

pub fn parse_key_name(name: &str) -> Option<Key> {
    match name.to_ascii_lowercase().as_str() {
        "space" => Some(Key::Space),
        "enter" | "return" => Some(Key::Enter),
        "tab" => Some(Key::Tab),
        "backspace" => Some(Key::Backspace),
        "delete" | "del" => Some(Key::Delete),
        "insert" | "ins" => Some(Key::Insert),
        "home" => Some(Key::Home),
        "end" => Some(Key::End),
        "pageup" | "pgup" => Some(Key::PageUp),
        "pagedown" | "pgdn" => Some(Key::PageDown),
        "arrowleft" | "left" => Some(Key::ArrowLeft),
        "arrowright" | "right" => Some(Key::ArrowRight),
        "arrowup" | "up" => Some(Key::ArrowUp),
        "arrowdown" | "down" => Some(Key::ArrowDown),
        "openbracket" | "[" => Some(Key::OpenBracket),
        "closebracket" | "]" => Some(Key::CloseBracket),
        "backslash" | "\\" => Some(Key::Backslash),
        "slash" | "/" | "?" => Some(Key::Slash),
        "period" | "." => Some(Key::Period),
        "comma" | "," => Some(Key::Comma),
        "semicolon" | ";" => Some(Key::Semicolon),
        "quote" | "'" => Some(Key::Quote),
        "minus" | "-" => Some(Key::Minus),
        "plus" | "+" => Some(Key::Plus),
        "equals" | "=" => Some(Key::Equals),
        "backtick" | "`" => Some(Key::Backtick),
        "colon" | ":" => Some(Key::Colon),
        "questionmark" => Some(Key::Questionmark),
        "exclamationmark" => Some(Key::Exclamationmark),
        "pipe" => Some(Key::Pipe),
        "f1" => Some(Key::F1),
        "f2" => Some(Key::F2),
        "f3" => Some(Key::F3),
        "f4" => Some(Key::F4),
        "f5" => Some(Key::F5),
        "f6" => Some(Key::F6),
        "f7" => Some(Key::F7),
        "f8" => Some(Key::F8),
        "f9" => Some(Key::F9),
        "f10" => Some(Key::F10),
        "f11" => Some(Key::F11),
        "f12" => Some(Key::F12),
        "f13" => Some(Key::F13),
        "f14" => Some(Key::F14),
        "f15" => Some(Key::F15),
        "f16" => Some(Key::F16),
        "f17" => Some(Key::F17),
        "f18" => Some(Key::F18),
        "f19" => Some(Key::F19),
        "f20" => Some(Key::F20),
        "f21" => Some(Key::F21),
        "f22" => Some(Key::F22),
        "f23" => Some(Key::F23),
        "f24" => Some(Key::F24),
        "0" | "num0" => Some(Key::Num0),
        "1" | "num1" => Some(Key::Num1),
        "2" | "num2" => Some(Key::Num2),
        "3" | "num3" => Some(Key::Num3),
        "4" | "num4" => Some(Key::Num4),
        "5" | "num5" => Some(Key::Num5),
        "6" | "num6" => Some(Key::Num6),
        "7" | "num7" => Some(Key::Num7),
        "8" | "num8" => Some(Key::Num8),
        "9" | "num9" => Some(Key::Num9),
        "a" => Some(Key::A),
        "b" => Some(Key::B),
        "c" => Some(Key::C),
        "d" => Some(Key::D),
        "e" => Some(Key::E),
        "f" => Some(Key::F),
        "g" => Some(Key::G),
        "h" => Some(Key::H),
        "i" => Some(Key::I),
        "j" => Some(Key::J),
        "k" => Some(Key::K),
        "l" => Some(Key::L),
        "m" => Some(Key::M),
        "n" => Some(Key::N),
        "o" => Some(Key::O),
        "p" => Some(Key::P),
        "q" => Some(Key::Q),
        "r" => Some(Key::R),
        "s" => Some(Key::S),
        "t" => Some(Key::T),
        "u" => Some(Key::U),
        "v" => Some(Key::V),
        "w" => Some(Key::W),
        "x" => Some(Key::X),
        "y" => Some(Key::Y),
        "z" => Some(Key::Z),
        _ => None,
    }
}

pub fn key_display_name(key: Key) -> String {
    match key {
        Key::OpenBracket => "OpenBracket".to_string(),
        Key::CloseBracket => "CloseBracket".to_string(),
        Key::Backslash => "Backslash".to_string(),
        Key::Slash => "Slash".to_string(),
        Key::Period => "Period".to_string(),
        Key::Comma => "Comma".to_string(),
        Key::Plus => "Plus".to_string(),
        Key::Equals => "Equals".to_string(),
        Key::Minus => "Minus".to_string(),
        Key::Quote => "Quote".to_string(),
        Key::Semicolon => "Semicolon".to_string(),
        Key::Backtick => "Backtick".to_string(),
        Key::Colon => "Colon".to_string(),
        Key::Questionmark => "Questionmark".to_string(),
        Key::Exclamationmark => "Exclamationmark".to_string(),
        Key::Pipe => "Pipe".to_string(),
        other => format!("{:?}", other),
    }
}

pub fn effective_shortcut(config: &AppConfig, action_id: &str) -> String {
    if let Some(custom) = config.custom_keybindings.get(action_id) {
        if !custom.trim().is_empty() {
            return custom.clone();
        }
    }
    SHORTCUT_DEFS
        .iter()
        .find(|d| d.id == action_id)
        .map(|d| d.default_key.to_string())
        .unwrap_or_default()
}

pub fn is_action_pressed(input: &egui::InputState, config: &AppConfig, action_id: &str) -> bool {
    let spec = effective_shortcut(config, action_id);
    ParsedKeyCombo::parse(&spec).is_some_and(|combo| combo.matches_input(input))
}

#[derive(Default)]
pub struct ShortcutEditorState {
    pub search_query: String,
    pub capturing_action_id: Option<String>,
}

/// Reusable Keybinding Editor + Searchable Shortcut Cheat Sheet used by both
/// `ShortcutsDialog` and `PreferencesDialog` ("Keyboard Shortcuts").
pub fn render_shortcut_editor_contents(
    ui: &mut egui::Ui,
    state: &mut ShortcutEditorState,
    config: &mut AppConfig,
) {
    let skin = VortexTheme::current_skin();

    // Capture next pressed key when rebinding
    if let Some(target_id) = state.capturing_action_id.clone() {
        let mut captured: Option<String> = None;
        let mut cancelled = false;

        ui.input(|i| {
            if i.key_pressed(Key::Escape) {
                cancelled = true;
                return;
            }
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = ev
                {
                    if matches!(key, Key::Escape) {
                        cancelled = true;
                        return;
                    }
                    let ctrl = modifiers.ctrl || modifiers.command;
                    let formatted = ParsedKeyCombo::format_combo(ctrl, modifiers.shift, modifiers.alt, *key);
                    captured = Some(formatted);
                    break;
                }
            }
        });

        if cancelled {
            state.capturing_action_id = None;
        } else if let Some(binding) = captured {
            let is_default = SHORTCUT_DEFS
                .iter()
                .find(|d| d.id == target_id)
                .is_some_and(|d| d.default_key.eq_ignore_ascii_case(&binding));
            if is_default {
                config.custom_keybindings.remove(&target_id);
            } else {
                config.custom_keybindings.insert(target_id, binding);
            }
            let _ = config.save();
            state.capturing_action_id = None;
        }
    }

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.search_query)
                .hint_text("Search actions or keys (e.g. 'subtitle', 'Ctrl+O', 'speed')...")
                .desired_width((ui.available_width() - 140.0).max(180.0)),
        );
        if !state.search_query.is_empty() && ui.small_button("✕").clicked() {
            state.search_query.clear();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(RichText::new("↺ Reset All").size(11.0))
                .on_hover_text("Restore every keyboard shortcut to default")
                .clicked()
            {
                config.custom_keybindings.clear();
                state.capturing_action_id = None;
                let _ = config.save();
            }
        });
    });

    if let Some(ref cap_id) = state.capturing_action_id {
        let action_label = SHORTCUT_DEFS
            .iter()
            .find(|d| d.id == cap_id)
            .map(|d| d.label)
            .unwrap_or(cap_id);
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Listening for key combo for \"{}\"... (Press Esc to cancel)", action_label))
                .size(11.5)
                .strong()
                .color(skin.accent_primary),
        );
    }

    ui.add_space(4.0);
    let query = state.search_query.trim().to_lowercase();

    egui::ScrollArea::vertical()
        .id_salt("vortex_shortcut_editor_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut last_cat = "";
            for def in SHORTCUT_DEFS {
                let current = effective_shortcut(config, def.id);
                if !query.is_empty()
                    && !def.label.to_lowercase().contains(&query)
                    && !def.category.to_lowercase().contains(&query)
                    && !current.to_lowercase().contains(&query)
                {
                    continue;
                }

                if def.category != last_cat {
                    last_cat = def.category;
                    ui.add_space(6.0);
                    ui.label(RichText::new(last_cat).size(11.5).strong().color(skin.accent_primary));
                    ui.separator();
                }

                let is_custom = config.custom_keybindings.contains_key(def.id);
                let is_capturing = state.capturing_action_id.as_deref() == Some(def.id);
                let current_parsed = ParsedKeyCombo::parse(&current);
                let conflict_count = SHORTCUT_DEFS
                    .iter()
                    .filter(|other| {
                        if other.id == def.id {
                            return false;
                        }
                        let other_str = effective_shortcut(config, other.id);
                        match (&current_parsed, ParsedKeyCombo::parse(&other_str)) {
                            (Some(a), Some(b)) => a == &b,
                            _ => other_str.eq_ignore_ascii_case(&current),
                        }
                    })
                    .count();

                ui.horizontal(|ui| {
                    ui.set_min_height(24.0);
                    ui.label(
                        RichText::new(def.label)
                            .size(11.5)
                            .color(if is_custom { Color32::WHITE } else { skin.text_primary }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_custom && ui.small_button("↺").on_hover_text("Reset to default").clicked() {
                            config.custom_keybindings.remove(def.id);
                            let _ = config.save();
                        }
                        let btn_text = if is_capturing {
                            "Press key...".to_string()
                        } else {
                            current.clone()
                        };
                        let btn = egui::Button::new(
                            RichText::new(btn_text)
                                .monospace()
                                .size(11.0)
                                .color(if is_capturing {
                                    skin.bg_panel
                                } else if conflict_count > 0 {
                                    Color32::from_rgb(255, 130, 120)
                                } else if is_custom {
                                    skin.accent_primary
                                } else {
                                    skin.text_secondary
                                }),
                        )
                        .fill(if is_capturing {
                            skin.accent_primary
                        } else {
                            Color32::from_rgb(22, 25, 34)
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if conflict_count > 0 {
                                Color32::from_rgb(220, 90, 90)
                            } else {
                                Color32::from_rgb(48, 54, 72)
                            },
                        ))
                        .corner_radius(CornerRadius::same(4))
                        .min_size(Vec2::new(115.0, 20.0));
                        let resp = ui.add(btn);
                        if conflict_count > 0 {
                            resp.clone().on_hover_text("Duplicate binding assigned to another action");
                        }
                        if resp.clicked() {
                            state.capturing_action_id = if is_capturing {
                                None
                            } else {
                                Some(def.id.to_string())
                            };
                        }
                    });
                });
            }
        });
}

#[derive(Default)]
pub struct ShortcutsDialog {
    pub is_open: bool,
    pub editor: ShortcutEditorState,
}

impl ShortcutsDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render(&mut self, ctx: &egui::Context, config: &mut AppConfig) -> Option<egui::Rect> {
        if !self.is_open {
            self.editor.capturing_action_id = None;
            return None;
        }
        let mut open = self.is_open;
        let mut captured_rect = None;
        if let Some(r) = crate::ui::native_window::show_native_window(
            ctx,
            "vortex_shortcuts_dialog",
            "⌨ Keyboard Shortcuts & Keybinder (F2 / ?)",
            Vec2::new(620.0, 540.0),
            true,
            &mut open,
            |ui| {
                render_shortcut_editor_contents(ui, &mut self.editor, config);
            },
        ) {
            captured_rect = Some(r);
        }
        self.is_open = open;
        captured_rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_key_combos_with_modifiers() {
        let c = ParsedKeyCombo::parse("Ctrl+Shift+O").expect("should parse Ctrl+Shift+O");
        assert!(c.ctrl);
        assert!(c.shift);
        assert!(!c.alt);
        assert_eq!(c.key, Key::O);

        let sp = ParsedKeyCombo::parse("Space").expect("should parse Space");
        assert!(!sp.ctrl && !sp.shift && !sp.alt);
        assert_eq!(sp.key, Key::Space);
    }

    #[test]
    fn effective_shortcut_uses_override_when_present() {
        let mut cfg = AppConfig::default();
        assert_eq!(effective_shortcut(&cfg, "play_pause"), "Space");
        cfg.custom_keybindings.insert("play_pause".to_string(), "K".to_string());
        assert_eq!(effective_shortcut(&cfg, "play_pause"), "K");
    }
}
