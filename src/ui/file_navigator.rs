use super::theme::VortexTheme;
use eframe::egui::{self, Color32, RichText};
use std::fs;
use std::path::{Path, PathBuf};

pub struct FileNavigatorSidebar {
    pub is_open: bool,
    pub current_dir: PathBuf,
    pub files: Vec<PathBuf>,
}

impl Default for FileNavigatorSidebar {
    fn default() -> Self {
        let initial_dir = dirs::video_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let mut s = Self {
            is_open: false,
            current_dir: initial_dir,
            files: Vec::new(),
        };
        s.refresh();
        s
    }
}

impl FileNavigatorSidebar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn refresh(&mut self) {
        self.files.clear();
        if let Ok(entries) = fs::read_dir(&self.current_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() || p.is_file() {
                    self.files.push(p);
                }
            }
        }
        self.files.sort_by(|a, b| {
            match (a.is_dir(), b.is_dir()) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => natord::compare(&a.to_string_lossy(), &b.to_string_lossy()),
            }
        });
    }

    pub fn render(&mut self, ctx: &egui::Context, file_to_open: &mut Option<PathBuf>) {
        if !self.is_open {
            return;
        }

        let mut open_flag = self.is_open;
        let mut nav_dir: Option<PathBuf> = None;
        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_file_navigator_window",
            "📁 File Explorer Navigator",
            eframe::egui::Vec2::new(320.0, 480.0),
            false,
            &mut open_flag,
            |ui| {
                ui.horizontal(|ui| {
                    if ui.button("⬆ Parent").clicked() {
                        if let Some(parent) = self.current_dir.parent() {
                            nav_dir = Some(parent.to_path_buf());
                        }
                    }
                    ui.label(RichText::new(self.current_dir.file_name().unwrap_or_else(|| self.current_dir.as_os_str()).to_string_lossy()).strong().color(VortexTheme::current_skin().accent_primary));
                });
                ui.separator();

                egui::ScrollArea::vertical().id_salt("file_navigator_scroll").show(ui, |ui| {
                    for f in &self.files {
                        let is_dir = f.is_dir();
                        let name = f.file_name().unwrap_or_default().to_string_lossy();
                        let label = if is_dir { format!("📁 {}", name) } else { name.to_string() };
                        if ui.selectable_label(false, label).clicked() {
                            if is_dir {
                                nav_dir = Some(f.clone());
                            } else {
                                *file_to_open = Some(f.clone());
                            }
                        }
                    }
                });
        },
        );
        if let Some(dir) = nav_dir {
            self.current_dir = dir;
            self.refresh();
        }
        self.is_open = open_flag;
    }
}
