//! `[display]` section of the config: CLI presentation and reasoning settings.

use crate::ReasoningDisplayMode;
use serde::{Deserialize, Serialize};

/// Display configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplayConfig {
    /// Enable debug socket for external control (default: false)
    pub debug_socket: bool,
    /// Render emoji in terminal-facing CLI output (default: true)
    pub emoji: bool,
    /// Show thinking/reasoning content by default (default: true)
    pub show_thinking: bool,
    /// How to display reasoning/thinking content (off/full/current).
    /// When unset, falls back to `show_thinking` (true => full, false => off).
    #[serde(
        default,
        deserialize_with = "crate::serde_lenient::lenient_optional_enum"
    )]
    pub(crate) reasoning_display: Option<ReasoningDisplayMode>,
    /// `[display]` keys owned by terminal and desktop clients (theme, colors,
    /// diff mode, animations, ...). Headless never interprets them, but it
    /// must round-trip them verbatim so a settings save never wipes them from
    /// the shared config file.
    #[serde(flatten)]
    pub client_settings: toml::Table,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            debug_socket: false,
            emoji: true,
            show_thinking: true,
            reasoning_display: Some(ReasoningDisplayMode::Full),
            client_settings: toml::Table::new(),
        }
    }
}

impl DisplayConfig {
    /// Resolve the effective reasoning display mode. Prefers the explicit
    /// `reasoning_display` field, falling back to the legacy `show_thinking`
    /// boolean (true => Full, false => Off) when unset.
    pub fn reasoning_display(&self) -> ReasoningDisplayMode {
        self.reasoning_display.unwrap_or(if self.show_thinking {
            ReasoningDisplayMode::Full
        } else {
            ReasoningDisplayMode::Off
        })
    }

    /// Whether the user explicitly chose a reasoning display mode, as opposed
    /// to inheriting the legacy `show_thinking` fallback. Front-ends use this
    /// to apply their own default without overriding a deliberate choice.
    pub fn has_explicit_reasoning_display(&self) -> bool {
        self.reasoning_display.is_some()
    }

    /// Set the reasoning display mode and keep `show_thinking` in sync so the
    /// provider request path (which still keys off `show_thinking`) requests
    /// reasoning whenever any display mode is active.
    pub fn set_reasoning_display(&mut self, mode: ReasoningDisplayMode) {
        self.reasoning_display = Some(mode);
        self.show_thinking = !matches!(mode, ReasoningDisplayMode::Off);
    }

    /// Whether reasoning content should be generated/requested at all.
    pub fn reasoning_enabled(&self) -> bool {
        !matches!(self.reasoning_display(), ReasoningDisplayMode::Off)
    }
}

#[cfg(test)]
mod tests {
    use super::DisplayConfig;
    use crate::ReasoningDisplayMode;

    #[test]
    fn thinking_is_shown_in_full_by_default() {
        let default = DisplayConfig::default();
        assert!(default.show_thinking);
        assert_eq!(default.reasoning_display(), ReasoningDisplayMode::Full);

        let missing: DisplayConfig = serde_json::from_str("{}").expect("display config");
        assert!(missing.show_thinking);
        assert_eq!(missing.reasoning_display(), ReasoningDisplayMode::Full);
    }

    #[test]
    fn client_settings_round_trip_verbatim() {
        let source = r##"
emoji = false
theme = "light"
diff_mode = "full-inline"
idle_animation = true

[colors]
user = "#8ab4f8"

[native_scrollbars]
chat = false
"##;
        let display: DisplayConfig = toml::from_str(source).expect("display config");
        assert!(!display.emoji);
        assert!(!display.client_settings.contains_key("emoji"));
        assert_eq!(display.client_settings["theme"].as_str(), Some("light"));

        let saved = toml::to_string_pretty(&display).expect("serialize");
        let original: toml::Table = toml::from_str(source).unwrap();
        let reparsed: toml::Table = toml::from_str(&saved).unwrap();
        for key in [
            "theme",
            "diff_mode",
            "idle_animation",
            "colors",
            "native_scrollbars",
        ] {
            assert_eq!(reparsed.get(key), original.get(key), "{key}");
        }
    }
}
