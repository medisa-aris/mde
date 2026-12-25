//! The menu bar drawn into the window header, for platforms that keep their
//! own title bar and have no application menu of their own.

use egui::ThemePreference;

use super::{Command, entry, shortcut};
use crate::app::View;

/// Draws the menus and returns the commands chosen this frame. They reach the
/// app through the next frame's input, like the native menu's events do.
pub fn bar(ui: &mut egui::Ui, view: View, theme: ThemePreference) -> Vec<Command> {
    let mut chosen = Vec::new();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.menu_button("File", |ui| {
            item(ui, &mut chosen, Command::New);
            item(ui, &mut chosen, Command::Open);
            ui.separator();
            item(ui, &mut chosen, Command::CloseTab);
            item(ui, &mut chosen, Command::Save);
            item(ui, &mut chosen, Command::SaveAs);
            ui.separator();
            item(ui, &mut chosen, Command::Quit);
        });
        ui.menu_button("Edit", |ui| {
            item(ui, &mut chosen, Command::Undo);
            item(ui, &mut chosen, Command::Redo);
            ui.separator();
            item(ui, &mut chosen, Command::Cut);
            item(ui, &mut chosen, Command::Copy);
            item(ui, &mut chosen, Command::Paste);
            item(ui, &mut chosen, Command::SelectAll);
            ui.separator();
            item(ui, &mut chosen, Command::Find);
            item(ui, &mut chosen, Command::FindNext);
            item(ui, &mut chosen, Command::FindPrevious);
        });
        ui.menu_button("View", |ui| {
            for v in [View::Editor, View::Split, View::Preview] {
                check(ui, &mut chosen, Command::View(v), v == view);
            }
            ui.separator();
            ui.menu_button("Theme", |ui| {
                for t in [
                    ThemePreference::Light,
                    ThemePreference::Dark,
                    ThemePreference::System,
                ] {
                    check(ui, &mut chosen, Command::Theme(t), t == theme);
                }
            });
            ui.separator();
            item(ui, &mut chosen, Command::Fullscreen);
        });
        ui.menu_button("Help", |ui| {
            item(ui, &mut chosen, Command::Shortcuts);
        });
    });
    chosen
}

fn item(ui: &mut egui::Ui, chosen: &mut Vec<Command>, command: Command) {
    let (_, title, keys) = entry(command);
    let button = egui::Button::new(title).shortcut_text(shortcut(keys));
    if ui.add(button).clicked() {
        chosen.push(command);
        ui.close();
    }
}

fn check(ui: &mut egui::Ui, chosen: &mut Vec<Command>, command: Command, on: bool) {
    let (_, title, keys) = entry(command);
    let button = egui::Button::selectable(on, title).shortcut_text(shortcut(keys));
    if ui.add(button).clicked() {
        chosen.push(command);
        ui.close();
    }
}