# Daemon session hibernation

The daemon releases reconstructible state from idle sessions while preserving canonical messages, provider handles and tool definitions.

### Configuration

```toml
[session]
hibernation_idle_secs = 1800
```

The default is 30 minutes. Set the value to `0` to disable idle hibernation.
`JCODE_HIBERNATION_IDLE_SECS` overrides the file value. Existing configuration
files without a `[session]` table inherit the default.

The daemon records `server_idle_hibernation_before` and `server_idle_hibernation_after` in `server:memory-history`. Each sweep purges retained heap after releasing session locks. RSS measures the whole process.
