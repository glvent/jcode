# Terminal spawn hook

The companion can open an external command in a terminal. Configure a spawn hook when a wrapper or terminal multiplexer should handle placement.

## Configuration

```toml
# ~/.jcode/config.toml
[terminal]
spawn_hook = "tmux new-window"
```

Or per-environment:

```bash
export JCODE_SPAWN_HOOK="tmux new-window"
# An empty value disables a config-file hook:
export JCODE_SPAWN_HOOK=
```

Env always wins over the config file.

## Contract

When an external terminal is requested and a hook is configured, jcode runs:

```
<spawn_hook> <jcode-binary> <args...>
```

- The hook command is parsed shell-style (quotes and backslash escapes work),
  but it is executed directly, not through a shell.
- The jcode binary and its full argument list are appended as extra argv
  entries (the familiar `$TERMINAL -e <cmd>` convention).
- The hook's working directory is the session working directory.
- The hook process is detached; jcode does not wait for it.
- If the hook fails to start (binary missing, parse error), jcode logs a
  warning and falls back to its built-in terminal detection.
