//! Lenient serde helpers for string-valued configuration enums.
//!
//! A single unrecognized enum value used to abort parsing of the *entire*
//! `config.toml`, so `Config::load` silently fell back to `Config::default()`
//! and every unrelated setting looked like it was ignored (issue #689).
//! Degrading the one field that is actually wrong is far better than
//! discarding the user's configuration.

use serde::Deserialize;

/// Deserialize an optional string-valued enum: an unrecognized value becomes `None`
/// ("not configured") rather than a config-wide parse failure.
pub(crate) fn lenient_optional_enum<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    let Some(raw) = Option::<String>::deserialize(deserializer)? else {
        return Ok(None);
    };
    let value = serde::de::value::StrDeserializer::<serde::de::value::Error>::new(raw.as_str());
    Ok(T::deserialize(value).ok())
}

/// Regression tests for issue #689: an unrecognized value in one `[display]`
/// field must not discard the rest of the user's configuration.
#[cfg(test)]
mod tests {
    use crate::{DisplayConfig, ReasoningDisplayMode};

    fn parse(json: &str) -> DisplayConfig {
        serde_json::from_str(json).expect("display config must still parse")
    }

    #[test]
    fn unknown_reasoning_display_falls_back_without_losing_other_fields() {
        let display = parse(r#"{"emoji": false, "reasoning_display": "nope"}"#);
        assert!(!display.emoji);
        assert!(
            !display.has_explicit_reasoning_display(),
            "an unparseable value means 'not configured'"
        );
    }

    /// Client-owned keys, valid or not, never break parsing.
    #[test]
    fn client_owned_keys_do_not_affect_parsing() {
        let display = parse(
            r#"{
                "emoji": false,
                "diagram_mode": "totally-bogus",
                "overscroll_status": "on",
                "reasoning_display": "current"
            }"#,
        );
        assert!(!display.emoji, "unrelated settings must survive");
        assert_eq!(display.reasoning_display(), ReasoningDisplayMode::Current);
        assert_eq!(
            display.client_settings["diagram_mode"].as_str(),
            Some("totally-bogus")
        );
    }
}
