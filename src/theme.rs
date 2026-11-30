//! Light / Dark / System preference.

use egui::{Color32, CornerRadius, FontFamily, FontId, TextStyle, ThemePreference};

const KEY: &str = "theme";

pub fn load(storage: Option<&dyn eframe::Storage>) -> ThemePreference {
    let name = storage.and_then(|s| s.get_string(KEY));
    match name.as_deref() {
        Some("light") => ThemePreference::Light,
        Some("dark") => ThemePreference::Dark,
        _ => ThemePreference::System,
    }
}

pub fn save(storage: &mut dyn eframe::Storage, preference: ThemePreference) {
    storage.set_string(KEY, label(preference).to_lowercase());
}

/// Colors of the header and tab bar.
pub struct Chrome {
    pub header: Color32,
    /// Behind the segmented control and the tabs.
    pub track: Color32,
    /// The selected segment, and hovered buttons.
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
}

impl Chrome {
    pub fn new(dark: bool) -> Self {
        let gray = Color32::from_gray;
        #[cfg(target_os = "macos")]
        let (header, track, raised, line, text, dim) = if dark {
            (50, 36, 94, 18, 230, 160)
        } else {
            (246, 225, 255, 205, 30, 100)
        };
        #[cfg(not(target_os = "macos"))]
        let (header, track, raised, line, text, dim) = if dark {
            (32, 43, 60, 24, 230, 160)
        } else {
            (243, 234, 255, 218, 26, 96)
        };
        Self {
            header: gray(header),
            track: gray(track),
            raised: gray(raised),
            line: gray(line),
            text: gray(text),
            dim: gray(dim),
        }
    }
}

/// The system fonts this platform's apps use, ahead of egui's bundled ones,
/// which stay as fallbacks. A missing file just leaves the bundled font in place.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (path, family) in system_fonts() {
        if let Ok(bytes) = std::fs::read(&path) {
            let name = path.to_string_lossy().into_owned();
            fonts
                .font_data
                .insert(name.clone(), egui::FontData::from_owned(bytes).into());
            fonts.families.entry(family).or_default().insert(0, name);
        }
    }
    ctx.set_fonts(fonts);
}

#[cfg(target_os = "windows")]
fn system_fonts() -> Vec<(std::path::PathBuf, FontFamily)> {
    let dir = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| r"C:\Windows".into())
        .join("Fonts");
    vec![
        (dir.join("segoeui.ttf"), FontFamily::Proportional),
        (dir.join("consola.ttf"), FontFamily::Monospace),
    ]
}

#[cfg(not(target_os = "windows"))]
fn system_fonts() -> Vec<(std::path::PathBuf, FontFamily)> {
    vec![
        (
            "/System/Library/Fonts/SFNS.ttf".into(),
            FontFamily::Proportional,
        ),
        (
            "/System/Library/Fonts/SFNSMono.ttf".into(),
            FontFamily::Monospace,
        ),
    ]
}

/// The platform's colors and shapes, with type sized for reading.
pub fn apply_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        for (name, font) in [
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Heading, FontId::proportional(28.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ] {
            style.text_styles.insert(name, font);
        }
        let dark = style.visuals.dark_mode;
        let gray = Color32::from_gray;
        let visuals = &mut style.visuals;
        visuals.panel_fill = if dark { gray(30) } else { gray(255) };
        visuals.window_fill = if dark { gray(44) } else { gray(246) };
        visuals.widgets.noninteractive.fg_stroke.color = if dark { gray(220) } else { gray(30) };

        #[cfg(target_os = "macos")]
        let (selection, hyperlink, cursor, radius) = if dark {
            (
                Color32::from_rgb(63, 99, 139),
                Color32::from_rgb(65, 156, 255),
                Color32::from_rgb(0, 122, 255),
                6,
            )
        } else {
            (
                Color32::from_rgb(179, 215, 255),
                Color32::from_rgb(0, 104, 218),
                Color32::from_rgb(0, 122, 255),
                6,
            )
        };
        #[cfg(not(target_os = "macos"))]
        let (selection, hyperlink, cursor, radius) = if dark {
            (
                Color32::from_rgb(0, 120, 212),
                Color32::from_rgb(76, 194, 255),
                Color32::from_rgb(76, 194, 255),
                4,
            )
        } else {
            (
                Color32::from_rgb(204, 232, 255),
                Color32::from_rgb(0, 102, 204),
                Color32::from_rgb(0, 120, 212),
                4,
            )
        };

        visuals.selection.bg_fill = selection;
        visuals.selection.stroke.color = if dark { gray(255) } else { gray(0) };
        visuals.hyperlink_color = hyperlink;
        visuals.text_cursor.stroke.color = cursor;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            widget.corner_radius = CornerRadius::same(radius);
        }
        visuals.window_corner_radius = CornerRadius::same(radius + 4);
        visuals.menu_corner_radius = CornerRadius::same(radius + 2);
    });
}

pub fn label(preference: ThemePreference) -> &'static str {
    match preference {
        ThemePreference::Light => "Light",
        ThemePreference::Dark => "Dark",
        ThemePreference::System => "System",
    }
}

pub fn menu(ui: &mut egui::Ui, preference: &mut ThemePreference) {
    ui.menu_button(label(*preference), |ui| {
        for choice in [
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System,
        ] {
            if ui.radio_value(preference, choice, label(choice)).clicked() {
                ui.ctx().set_theme(choice);
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("Theme");
}
