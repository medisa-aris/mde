//! The native macOS menu bar.

use std::sync::mpsc::{Receiver, channel};

use egui::ThemePreference;
use muda::accelerator::Accelerator;
use muda::{AboutMetadata, CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use super::{Command, entry};
use crate::app::View;

/// Menu items carry their position in the table as their id.
fn command(id: &str) -> Option<Command> {
    let index: usize = id.parse().ok()?;
    match crate::menu::COMMANDS.get(index) {
        Some((command, _, _)) => Some(*command),
        None => (index == crate::menu::COMMANDS.len()).then_some(Command::Shortcuts),
    }
}

fn accelerator(keys: &str) -> Option<Accelerator> {
    if keys.is_empty() {
        None
    } else {
        format!("Cmd+{keys}").parse().ok()
    }
}

fn item(command: Command) -> MenuItem {
    let (id, title, keys) = entry(command);
    MenuItem::with_id(id, title, true, accelerator(keys))
}

fn check(command: Command) -> CheckMenuItem {
    let (id, title, keys) = entry(command);
    CheckMenuItem::with_id(id, title, true, false, accelerator(keys))
}

fn separator() -> PredefinedMenuItem {
    PredefinedMenuItem::separator()
}

pub struct MenuBar {
    main: Menu,
    /// Shown while a system file dialog is open, whose text fields need the
    /// standard editing commands rather than ours.
    dialog: Menu,
    views: [CheckMenuItem; 3],
    themes: [CheckMenuItem; 3],
    checked: Option<(View, ThemePreference)>,
    commands: Receiver<Command>,
}

impl MenuBar {
    /// Builds and installs the menu bar. Must run on the main thread.
    pub fn install(ctx: &egui::Context) -> muda::Result<Self> {
        let (sender, commands) = channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            if let Some(command) = command(event.id.as_ref()) {
                // The receiver only goes away when the app is closing.
                let _ = sender.send(command);
                ctx.request_repaint();
            }
        })));

        let about = AboutMetadata {
            name: Some("mde".into()),
            version: Some(env!("CARGO_PKG_VERSION").into()),
            ..Default::default()
        };
        let app = Submenu::with_items(
            "mde",
            true,
            &[
                &PredefinedMenuItem::about(Some("About mde"), Some(about)),
                &separator(),
                &PredefinedMenuItem::services(None),
                &separator(),
                &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &separator(),
                &item(Command::Quit),
            ],
        )?;
        let file = Submenu::with_items(
            "File",
            true,
            &[
                &item(Command::New),
                &item(Command::Open),
                &separator(),
                &item(Command::CloseTab),
                &item(Command::Save),
                &item(Command::SaveAs),
            ],
        )?;
        let edit = Submenu::with_items(
            "Edit",
            true,
            &[
                &item(Command::Undo),
                &item(Command::Redo),
                &separator(),
                &item(Command::Cut),
                &item(Command::Copy),
                &item(Command::Paste),
                &item(Command::SelectAll),
                &separator(),
                &item(Command::Find),
                &item(Command::FindNext),
                &item(Command::FindPrevious),
            ],
        )?;
        let views = [View::Editor, View::Split, View::Preview].map(|v| check(Command::View(v)));
        let themes = [
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System,
        ]
        .map(|t| check(Command::Theme(t)));
        let theme = Submenu::with_items("Theme", true, &[&themes[0], &themes[1], &themes[2]])?;
        let view = Submenu::with_items(
            "View",
            true,
            &[
                &views[0],
                &views[1],
                &views[2],
                &separator(),
                &theme,
                &separator(),
                &PredefinedMenuItem::fullscreen(None),
            ],
        )?;
        let window = Submenu::with_items(
            "Window",
            true,
            &[
                &PredefinedMenuItem::minimize(None),
                &PredefinedMenuItem::maximize(Some("Zoom")),
                &separator(),
                &PredefinedMenuItem::bring_all_to_front(None),
            ],
        )?;
        let help = Submenu::with_items("Help", true, &[&item(Command::Shortcuts)])?;

        let main = Menu::new();
        main.append_items(&[&app, &file, &edit, &view, &window, &help])?;

        let dialog = Menu::new();
        dialog.append_items(&[
            &Submenu::with_items("mde", true, &[&PredefinedMenuItem::hide(None)])?,
            &Submenu::with_items(
                "Edit",
                true,
                &[
                    &PredefinedMenuItem::undo(None),
                    &PredefinedMenuItem::redo(None),
                    &separator(),
                    &PredefinedMenuItem::cut(None),
                    &PredefinedMenuItem::copy(None),
                    &PredefinedMenuItem::paste(None),
                    &PredefinedMenuItem::select_all(None),
                ],
            )?,
        ])?;

        main.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();

        Ok(Self {
            main,
            dialog,
            views,
            themes,
            checked: None,
            commands,
        })
    }

    pub fn commands(&self) -> impl Iterator<Item = Command> + '_ {
        self.commands.try_iter()
    }

    /// Keeps the check marks in step with the app. A click toggles a check
    /// mark by itself, so `force` rewrites them after any menu command.
    pub fn sync(&mut self, view: View, theme: ThemePreference, force: bool) {
        if !force && self.checked == Some((view, theme)) {
            return;
        }
        self.checked = Some((view, theme));
        for (item, v) in self
            .views
            .iter()
            .zip([View::Editor, View::Split, View::Preview])
        {
            item.set_checked(v == view);
        }
        for (item, t) in self.themes.iter().zip([
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System,
        ]) {
            item.set_checked(t == theme);
        }
    }

    pub fn use_dialog_menu(&self, dialog: bool) {
        if dialog {
            self.dialog.init_for_nsapp();
        } else {
            self.main.init_for_nsapp();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_maps_back_to_its_command_and_has_a_valid_shortcut() {
        for (command_in, _, keys) in crate::menu::COMMANDS {
            let (id, _, _) = entry(command_in);
            assert_eq!(command(&id), Some(command_in));
            assert_eq!(accelerator(keys).is_some(), !keys.is_empty(), "{keys}");
        }
        let (id, _, _) = entry(Command::Shortcuts);
        assert_eq!(command(&id), Some(Command::Shortcuts));
    }
}