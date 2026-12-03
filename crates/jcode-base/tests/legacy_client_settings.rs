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
