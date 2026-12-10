//! Evergreen UI's state and the commands that change it.
//!
//! Nothing here knows about egui or any other UI toolkit. The window, a future CLI and
//! automation all change [`State`] only through [`State::apply`], so each of them can do
//! everything a panel does.

use serde::{Deserialize, Serialize};

/// Which colour scheme the window uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    /// Follow the operating system.
    #[default]
    System,
    Light,
    Dark,
}

/// Everything the user can do. The UI turns clicks into these; it never edits [`State`] directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Increment,
    Decrement,
    Reset,
    SetTheme(Theme),
    SetCheckUpdatesAtStart(bool),
}

/// The persisted application state.
///
/// `#[serde(default)]` keeps settings files written by an older or newer version loadable:
/// a missing field takes its default instead of discarding the whole file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub count: i64,
    pub theme: Theme,
    /// Look for a newer version once at start. On by default; the user can turn it off.
    pub check_updates_at_start: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            count: 0,
            theme: Theme::default(),
            check_updates_at_start: true,
        }
    }
}

impl State {
    /// Runs one command. Arithmetic saturates, so no command can panic.
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Increment => self.count = self.count.saturating_add(1),
            Command::Decrement => self.count = self.count.saturating_sub(1),
            Command::Reset => self.count = 0,
            Command::SetTheme(theme) => self.theme = theme,
            Command::SetCheckUpdatesAtStart(on) => self.check_updates_at_start = on,
        }
    }

    /// Serialises the state for the settings store.
    pub fn to_json(&self) -> String {
        // A struct of plain integers and unit enums cannot fail to serialise.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads settings written by [`State::to_json`]. Damaged or foreign input gives the default
    /// state instead of an error: a broken settings file must never stop the app from starting.
    pub fn from_json(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }
}

/// GitHub repository (`owner/name`) that releases are published to and updates are read from.
/// Change this to your repository before the first release; updates stay off while it starts
/// with `owner/`.
pub const UPDATE_REPO: &str = "roggiii/evergreen-ui";

/// Ed25519 public key that update payloads must be signed with (`cargo xtask keygen` prints it).
/// All zeros would keep updates off.
pub const UPDATE_PUBLIC_KEY: [u8; 32] = [
    26, 174, 117, 154, 208, 202, 232, 234, 73, 10, 45, 68, 28, 121, 181, 218, 104, 28, 21, 80, 203, 128, 139, 180, 133,
    166, 116, 253, 105, 128, 230, 229,
];

/// The version this build reports for `--version` and the About line.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_and_decrement_move_the_count_in_opposite_directions() {
        let mut state = State::default();
        let start = state.count;
        state.apply(Command::Increment);
        assert!(state.count > start);
        state.apply(Command::Decrement);
        assert_eq!(state.count, start);
    }

    #[test]
    fn the_count_saturates_instead_of_overflowing() {
        let mut state = State {
            count: i64::MAX,
            ..State::default()
        };
        state.apply(Command::Increment);
        assert_eq!(state.count, i64::MAX);
        state.count = i64::MIN;
        state.apply(Command::Decrement);
        assert_eq!(state.count, i64::MIN);
    }

    #[test]
    fn reset_clears_the_count_but_keeps_the_theme() {
        let mut state = State::default();
        state.apply(Command::SetTheme(Theme::Dark));
        state.apply(Command::Increment);
        state.apply(Command::Reset);
        assert_eq!(state.count, 0);
        assert_eq!(state.theme, Theme::Dark);
    }

    #[test]
    fn the_update_check_is_on_by_default_and_can_be_turned_off() {
        let mut state = State::default();
        assert!(state.check_updates_at_start);
        state.apply(Command::SetCheckUpdatesAtStart(false));
        assert!(!state.check_updates_at_start);
        // An old settings file without the field keeps the default, not "off".
        assert!(State::from_json(r#"{"count": 3}"#).check_updates_at_start);
    }

    #[test]
    fn saved_state_loads_back_unchanged() {
        let mut state = State::default();
        state.apply(Command::Increment);
        state.apply(Command::SetTheme(Theme::Light));
        assert_eq!(State::from_json(&state.to_json()), state);
    }

    #[test]
    fn a_settings_file_missing_a_field_keeps_the_rest() {
        let loaded = State::from_json(r#"{"count": 7}"#);
        assert_eq!(loaded.count, 7);
        assert_eq!(loaded.theme, Theme::default());
    }

    #[test]
    fn damaged_settings_start_the_app_with_defaults() {
        for text in ["", "{", "not json", r#"{"count": "many"}"#, "[1, 2]"] {
            assert_eq!(State::from_json(text), State::default(), "{text:?}");
        }
    }
}
