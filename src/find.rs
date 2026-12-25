//! Search within the current document: the matches and the find bar.

use std::ops::Range;
use std::sync::Arc;

use egui::text::{CCursor, CCursorRange};
use egui::{Key, Modifiers};

/// What the user asked of the find bar this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Request {
    /// The query or an option changed.
    Changed,
    Next,
    Previous,
    Close,
}

#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub query: String,
    pub case_sensitive: bool,
    /// Byte ranges of the matches, in order.
    pub matches: Arc<[Range<usize>]>,
    /// The document, revision, query and case option `matches` were made from.
    searched: Option<(u64, u64, String, bool)>,
    /// Move the keyboard to the query field and select what is in it.
    pub focus: bool,
}

impl Find {
    /// Searches again if the document or the query has changed.
    pub fn update(&mut self, doc_id: u64, revision: u64, text: &str) {
        let current = matches!(
            &self.searched,
            Some((id, rev, query, case))
                if (*id, *rev, *case) == (doc_id, revision, self.case_sensitive)
                    && *query == self.query
        );
        if !current {
            self.matches = search(text, &self.query, self.case_sensitive).into();
            self.searched = Some((doc_id, revision, self.query.clone(), self.case_sensitive));
        }
    }

    /// Draws the bar. `selection` is the editor's, to number the current match.
    pub fn bar(&mut self, ui: &mut egui::Ui, selection: &Range<usize>) -> Option<Request> {
        let mut request = None;
        ui.horizontal(|ui| {
            let id = egui::Id::unique("find-query");
            let mut field = egui::TextEdit::singleline(&mut self.query)
                .id(id)
                .hint_text("Find")
                .desired_width(220.0)
                .show(ui);
            if std::mem::take(&mut self.focus) {
                field.response.request_focus();
                let end = CCursor::new(self.query.chars().count());
                let all = CCursorRange::two(CCursor::new(0), end);
                field.state.cursor.set_char_range(Some(all));
                field.state.store(ui.ctx(), id);
            }
            if field.response.changed() {
                request = Some(Request::Changed);
            }
            // A single-line field gives up focus on Enter; take it back.
            let enter = ui.input(|i| {
                i.key_pressed(Key::Enter)
                    .then(|| i.modifiers.contains(Modifiers::SHIFT))
            });
            if field.response.lost_focus()
                && let Some(backwards) = enter
            {
                field.response.request_focus();
                request = Some(if backwards {
                    Request::Previous
                } else {
                    Request::Next
                });
            }

            let case = ui
                .toggle_value(&mut self.case_sensitive, "Aa")
                .on_hover_text("Match case");
            if case.changed() {
                request = Some(Request::Changed);
            }
            let found = !self.matches.is_empty();
            if ui
                .add_enabled(found, egui::Button::new("↑"))
                .on_hover_text("Previous match (Shift+Enter)")
                .clicked()
            {
                request = Some(Request::Previous);
            }
            if ui
                .add_enabled(found, egui::Button::new("↓"))
                .on_hover_text("Next match (Enter)")
                .clicked()
            {
                request = Some(Request::Next);
            }
            if ui.button("✕").on_hover_text("Close (Esc)").clicked() {
                request = Some(Request::Close);
            }

            if !self.query.is_empty() {
                let total = self.matches.len();
                ui.weak(match self.matches.iter().position(|m| m == selection) {
                    _ if total == 0 => "No results".to_owned(),
                    Some(i) => format!("{} of {total}", i + 1),
                    None if total == 1 => "1 match".to_owned(),
                    None => format!("{total} matches"),
                });
            }
        });
        request
    }
}

/// Byte ranges of the non-overlapping places `query` occurs in `text`.
pub fn search(text: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    let fold = |c: char| {
        if case_sensitive {
            c
        } else {
            c.to_lowercase().next().unwrap_or(c)
        }
    };
    let needle: Vec<char> = query.chars().map(fold).collect();
    let mut found = Vec::new();
    let Some(&first) = needle.first() else {
        return found;
    };
    let mut skip_to = 0;
    for (start, c) in text.char_indices() {
        if start < skip_to || fold(c) != first {
            continue;
        }
        let mut rest = text[start..].chars();
        let mut length = 0;
        let whole = needle.iter().all(|&want| {
            rest.next().is_some_and(|c| {
                length += c.len_utf8();
                fold(c) == want
            })
        });
        if whole {
            skip_to = start + length;
            found.push(start..skip_to);
        }
    }
    found
}

/// The first match at or after `from`, wrapping around to the top.
pub fn at_or_after(matches: &[Range<usize>], from: usize) -> Option<Range<usize>> {
    let i = matches.partition_point(|m| m.start < from);
    matches.get(i).or_else(|| matches.first()).cloned()
}

/// The last match ending at or before `to`, wrapping around to the bottom.
pub fn before(matches: &[Range<usize>], to: usize) -> Option<Range<usize>> {
    let i = matches.partition_point(|m| m.end <= to);
    matches[..i].last().or_else(|| matches.last()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_occurrence() {
        assert_eq!(search("aaaa", "aa", true), [0..2, 2..4]);
        assert_eq!(search("One one ONE", "one", false), [0..3, 4..7, 8..11]);
        assert_eq!(search("One one ONE", "one", true), [4..7]);
        assert!(search("abc", "", false).is_empty());
        assert!(search("ab", "abc", false).is_empty());
    }

    #[test]
    fn ranges_stay_on_character_boundaries() {
        let text = "É é 漢字 é";
        for m in search(text, "é", false) {
            assert_eq!(text[m].to_lowercase(), "é");
        }
        assert_eq!(search(text, "é", false).len(), 3);
        assert_eq!(&text[search(text, "字", false)[0].clone()], "字");
    }

    #[test]
    fn stepping_wraps_around() {
        let found = [2..4, 8..10];
        assert_eq!(at_or_after(&found, 0), Some(2..4));
        assert_eq!(at_or_after(&found, 4), Some(8..10));
        assert_eq!(at_or_after(&found, 9), Some(2..4));
        assert_eq!(before(&found, 8), Some(2..4));
        assert_eq!(before(&found, 2), Some(8..10));
        assert_eq!(at_or_after(&[], 0), None);
        assert_eq!(before(&[], 0), None);
    }
}
