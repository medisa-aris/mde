//! Application commands, and the menu bar that issues them.

use egui::ThemePreference;

use crate::app::View;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::MenuBar;

#[cfg(not(target_os = "macos"))]
mod drawn;
#[cfg(not(target_os = "macos"))]
pub use drawn::bar;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    New,
    Open,
    Save,
    SaveAs,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    FindNext,
    FindPrevious,
    View(View),
    Theme(ThemePreference),
    Fullscreen,
    Shortcuts,
}

/// The key this platform builds its shortcuts on.
#[cfg(target_os = "macos")]
pub const COMMAND_KEY: &str = "Cmd";
#[cfg(not(target_os = "macos"))]
pub const COMMAND_KEY: &str = "Ctrl";

#[cfg(target_os = "macos")]
const QUIT: &str = "Quit mde";
#[cfg(not(target_os = "macos"))]
const QUIT: &str = "Exit";

/// Menu items are identified by their position in this table. The last field
/// holds the shortcut's keys, without the platform's command key.
const COMMANDS: [(Command, &str, &str); 22] = [
    (Command::New, "New", "N"),
    (Command::Open, "Open…", "O"),
    (Command::Save, "Save", "S"),
    (Command::SaveAs, "Save As…", "Shift+S"),
    (Command::CloseTab, "Close Tab", "W"),
    (Command::Quit, QUIT, "Q"),
    (Command::Undo, "Undo", "Z"),
    (Command::Redo, "Redo", "Shift+Z"),
    (Command::Cut, "Cut", "X"),
    (Command::Copy, "Copy", "C"),
    (Command::Paste, "Paste", "V"),
    (Command::SelectAll, "Select All", "A"),
    (Command::Find, "Find…", "F"),
    (Command::FindNext, "Find Next", "G"),
    (Command::FindPrevious, "Find Previous", "Shift+G"),
    (Command::View(View::Editor), "Editor", "1"),
    (Command::View(View::Split), "Split", "2"),
    (Command::View(View::Preview), "Preview", "3"),
    (Command::Theme(ThemePreference::Light), "Light", ""),
    (Command::Theme(ThemePreference::Dark), "Dark", ""),
    (Command::Theme(ThemePreference::System), "System", ""),
    (Command::Fullscreen, "Full Screen", ""),
];

/// A command's position in the table, its title and its shortcut keys.
fn entry(command: Command) -> (String, &'static str, &'static str) {
    let (index, (_, title, keys)) = COMMANDS
        .iter()
        .enumerate()
        .find(|(_, (c, _, _))| *c == command)
        .unwrap_or((
            COMMANDS.len(),
            &(Command::Shortcuts, "Keyboard Shortcuts", ""),
        ));
    (index.to_string(), title, keys)
}

/// The shortcut as the menus show it. Empty when the command has none.
pub fn shortcut(keys: &str) -> String {
    if keys.is_empty() {
        String::new()
    } else {
        format!("{COMMAND_KEY}+{keys}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_carry_the_platforms_command_key() {
        assert_eq!(shortcut("N"), format!("{COMMAND_KEY}+N"));
        assert_eq!(shortcut("Shift+S"), format!("{COMMAND_KEY}+Shift+S"));
        assert_eq!(shortcut(""), "");
    }

    #[test]
    fn the_help_item_sits_outside_the_table() {
        let (id, title, keys) = entry(Command::Shortcuts);
        assert_eq!(id, COMMANDS.len().to_string());
        assert_eq!(title, "Keyboard Shortcuts");
        assert!(keys.is_empty());
    }
}