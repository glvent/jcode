use jcode_base::config::Config;

#[test]
fn legacy_client_settings_survive_a_headless_config_save() {
    let original: toml::Table = toml::from_str(
        r#"
[keybindings]
scroll_up = "ctrl+k"

[launch_hotkeys]
enabled = true
entries = [{ chord = "cmd+;", dir = "$HOME" }]
"#,
    )
    .unwrap();
    let cfg: Config = original.clone().try_into().unwrap();
    let saved = toml::Table::try_from(cfg).unwrap();

    for key in ["keybindings", "launch_hotkeys"] {
        assert_eq!(saved.get(key), original.get(key));
    }
}

#[test]
fn client_owned_display_settings_survive_a_headless_config_save() {
    let original: toml::Table = toml::from_str(
        r##"
[display]
emoji = false
theme = "dark"
diff_mode = "file"
centered = true

[display.colors]
accent = "#ff8800"

[display.native_scrollbars]
chat = false
"##,
    )
    .unwrap();
    let cfg: Config = original.clone().try_into().unwrap();
    assert!(!cfg.display.emoji);
    let saved = toml::Table::try_from(cfg).unwrap();
    let saved_display = saved["display"].as_table().unwrap();

    for (key, value) in original["display"].as_table().unwrap() {
        assert_eq!(saved_display.get(key), Some(value), "display.{key}");
    }
}
