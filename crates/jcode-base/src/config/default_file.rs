use super::*;
use std::path::PathBuf;

impl Config {
    /// Create a default config file with comments
    pub fn create_default_config_file() -> anyhow::Result<PathBuf> {
        let path = Self::path().ok_or_else(|| anyhow::anyhow!("No config path"))?;

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(&path, Self::default_config_file_contents())?;
        Ok(path)
    }

    /// The commented config template written by [`Self::create_default_config_file`].
    ///
    /// Exposed separately so tests can check that the template we ship actually
    /// parses and documents the options it claims to.
    pub fn default_config_file_contents() -> String {
        let default_content = r##"# jcode configuration file
# Location: ~/.jcode/config.toml
#
# Environment variables override these settings.

[cloud]
# Scoped local resource access after handoff, in seconds (default: 24 hours).
# Set to 0 to disable. Disconnecting or switching sessions still revokes access.
local_access_seconds = 86400

[dictation]
# External speech-to-text command.
# The command should record/transcribe speech and print the final transcript to stdout.
# You can include any tool-specific flags here too, for example a grammar target.
# Examples:
# command = "~/.local/bin/my-whisper-script"
# command = "~/.local/bin/my-whisper-script --grammar-target code"
command = ""

# Max seconds to wait for the dictation command to finish (0 = no timeout)
timeout_secs = 90

# Extra names or terms to help built-in voice transcription recognize them.
# Jcode's own product names are always included.
# vocabulary = ["Kubernetes", "Alice Zhang"]

# Microphone recorder for built-in voice input.
# Empty auto-detects pw-record, parecord, arecord, rec (SoX), or ffmpeg.
# A custom command must print raw mono 16 kHz signed 16-bit little-endian PCM.
# recorder = "arecord -q -t raw -f S16_LE -r 16000 -c 1 -"

[display]
# Include model reasoning in session history and CLI output.
show_thinking = true
reasoning_display = "full"
emoji = true

[features]
# Check for and install updates during startup. Set to false for the persistent
# equivalent of passing --no-update on every invocation.
check_updates = true
# Memory: retrieval + extraction sidecar features
memory = true
# Swarm: multi-session coordination features
swarm = true
# Mermaid: render Mermaid code blocks and tell the model that diagrams are supported
mermaid = true
# Auto-poke: automatically nudge the model to continue when it stops with
# incomplete todos. /poke on and /poke off still override this per session.
auto_poke = true
# Optional automatic todo quality reviews (confidence, ownership, long-session,
# and aggregate weak-point checks). Disabled by default.
# Requires auto-poke. Does not control the display-only completion report.
todo_gate_digest = false
# Show which disabled end-of-turn gates would have fired in completion reports.
# Display only. Does not enable gates or follow-up turns.
todo_gate_diagnostics = false
# Inject timestamps into user messages and tool results sent to the model
message_timestamps = true
# Persist memory injections into session history instead of sending them as request-only ephemeral context
persist_memory_injections = false
# Show an in-chat warning when a request misses the KV cache for a harness-caused
# (avoidable) reason: system prompt, tool set, or message prefix changed. These
# should essentially never happen and indicate a prefix-cache bug.
kv_cache_miss_notices = true
# Update channel: "stable" (releases only) or "main" (latest commits on push)
# Set to "main" for bleeding edge updates every time code is pushed
update_channel = "stable"

[websearch]
# Use the model provider's own server-side search (Anthropic web_search on the
# first-party API, OpenAI Responses web_search) whenever the active
# provider/model supports it. Searches then run on the provider's side, so they
# work on servers where DuckDuckGo/Bing scraping is blocked and need no extra
# key. Providers without native search use the local engines below.
# Anthropic API keys are billed about $10 per 1,000 searches.
prefer_native = true
# Local websearch engine: "duckduckgo", "bing", "kagi", "searxng", "custom", or "native"
# ("native" forces prefer_native on and otherwise runs fallback_engines).
engine = "duckduckgo"
# Local engines to try on errors or empty results. Default falls back to keyless Bing HTML.
fallback_engines = ["bing"]
# Bring your own Bing Search API key for primary Bing searches. Prefer using an env var.
# Fallback Bing searches intentionally use keyless HTML search.
# bing_api_key_env = "JCODE_BING_API_KEY"
# bing_api_key = ""
# Bing market/region, for example "en-US" or "zh-CN".
bing_market = "en-US"
# Kagi Search API v1: set engine = "kagi" and prefer_native = false above.
# Export the API key in this variable. Kagi searches incur API charges.
# kagi_api_key_env = "KAGI_API_KEY"
# Set fallback_engines = [] above to keep queries from reaching other backends.
# Setup and API behavior: docs/kagi-web-search.md
# SearXNG instance for the "searxng" engine. On some hosts (commonly Linux),
# DuckDuckGo and Bing block scraped requests via TLS fingerprinting / IP
# reputation and return an anti-bot page with no results. Pointing at a SearXNG
# instance (self-hosted or trusted public) with the JSON format enabled avoids
# this. Configure here or via the JCODE_SEARXNG_URL environment variable, then
# set engine = "searxng" or add it to fallback_engines.
# searxng_url = "https://searx.example.org"
# Native search options (prefer_native):
# Max provider searches per request (Anthropic only). Caps spend. 0 = no cap.
# native_max_uses = 5
# Restrict results to these domains (Anthropic and OpenAI), or block domains
# (Anthropic only). Set one list, not both.
# native_allowed_domains = ["docs.rs", "developer.mozilla.org"]
# native_blocked_domains = ["example.com"]
# Anthropic tool version. "web_search_20260209" and newer are sent with
# allowed_callers = ["direct"].
# native_anthropic_tool_version = "web_search_20250305"

# Custom HTTP JSON search: set engine = "custom" and prefer_native = false above.
# Set fallback_engines = [] above if private queries must not reach Bing on failure.
# See docs/custom-web-search.md for GET/POST, authentication and JSON pointers.
# [websearch.custom]
# endpoint = "https://search.example.org/api"
# method = "GET"
# query_param = "q"
# count_param = "count" # optional; omit to send no count parameter
# params = { format = "json" }
# headers = { Accept = "application/json" }
# header_env = { Authorization = "SEARCH_AUTH" } # complete value, e.g. Bearer ...
# results_pointer = "/results"
# title_pointer = "/title"
# url_pointer = "/url"
# snippet_pointer = "/snippet"

[tools]
# Opt into Jev browser handoff. Default off, direct browser actions still work.
# Env override: JCODE_BROWSER_HANDOFF=1 to enable.
browser_handoff = false
# Automatically hand long-running tool calls to the background after this many
# milliseconds. Default: 3000 (3 seconds). Set 0 to disable automatic handoff.
# Applies to streaming, nonstreaming, and SDK calls. bg wait stays foreground.
# This does not kill tools or change their own execution timeouts.
auto_background_timeout_ms = 3000
# Controls which built-in tools are sent to the model.
# Profiles: "full" (default), "minimal"/"lite", or "none".
# "acp" is a legacy name for "full".
# minimal keeps core coding tools only: bash, read, write, edit, multiedit,
# apply_patch, patch, agentgrep, glob, grep, and ls.
profile = "full"
# Explicit allow-list. When non-empty, only these tools are exposed.
# enabled = ["bash", "read", "write", "apply_patch", "agentgrep", "ls"]
# All built-in tools, including gmail, are exposed by the full profile.
# Use enabled = ["*"] to explicitly select the unrestricted full toolset.
# Hide selected tools after applying the profile/allow-list.
# disabled = ["browser", "gmail", "swarm"]
# Disable all built-in tools unless enabled is set.
disable_base_tools = false
# MCP tool exposure. "auto" never changes the cached tool list when MCP
# servers connect, reconnect, or register late, so the provider prompt cache
# survives: Claude and OpenAI (gpt-5.4+) load MCP tools natively as deferred
# definitions; other providers use mcp action=search/call and learn
# new tools' schemas from the transcript. "deferred" behaves like "auto".
# "on-demand" always uses mcp action=search/call without advertising
# per-server definitions, even when native deferred loading is supported.
# "eager" sends every server tool definition in the tool list; adding a
# server mid-session then invalidates the whole prompt cache.
# Env overrides: JCODE_MCP_TOOLS. mcp_tools_token_threshold is ignored and
# kept only so existing configs still parse.
mcp_tools = "auto"
mcp_tools_token_threshold = 8000
# Codemode is enabled by default. Adds a `codemode` tool that runs
# model-written JavaScript in an embedded QuickJS sandbox. Scripts call any
# other tool (including MCP tools) via `await tools.<name>(args)`, chain and
# parallelize calls, and keep intermediate results out of the conversation.
# Env override: JCODE_CODEMODE=0 to disable.
codemode = true

[compaction]
# Reactive uses fixed thresholds. Proactive predicts future growth.
mode = "reactive"
# Reactive starts at either threshold, whichever is reached first.
# Zero disables the absolute token threshold.
reactive_threshold = 0.80
reactive_threshold_tokens = 400000
# Proactive/semantic checks become eligible at either floor, whichever is
# reached first. This permits prediction, not unconditional compaction.
proactive_floor = 0.40
proactive_floor_tokens = 150000
# Set proactive_floor_tokens = 0 to use only the percentage floor.
# Per-provider threshold overrides (unset fields inherit from [compaction]):
# [compaction.providers.gemini]
# reactive_threshold_tokens = 300000

[acp]
# Agent Client Protocol adapter compatibility profile: standard, extended, or full.
# standard emits only spec-compatible ACP messages.
# extended/full additionally emit ignorable _jcode/* extension notifications.
profile = "standard"
# Tool profile requested when `jcode acp` starts the daemon itself.
# Existing daemons keep their current server-wide tool config.
# ACP clients get the same tools as the TUI. Use "minimal" to cut them down.
tool_profile = "full"

[provider]
# Default model (optional, uses provider default if not set)
# Set via /model picker with Ctrl+B to save as default
# default_model = "claude-opus-5-5"
# Default provider (optional: claude|anthropic-api|openai|openai-api|copilot|openrouter|...)
# When set, this provider is preferred on startup if available.
#   claude        = Claude via OAuth/subscription (token in ~/.jcode/auth.json)
#   anthropic-api = Claude via direct Anthropic API key (ANTHROPIC_API_KEY env
#                   or ~/.config/jcode/anthropic.env). API-key mode does NOT fall
#                   back to OAuth; configure the key first.
# `claude` and `anthropic-api` are distinct providers with distinct credentials.
# See docs/AUTH_CREDENTIAL_SOURCES.md for where each credential lives.
# default_provider = "copilot"
# OpenAI reasoning effort (none|minimal|low|medium|high|xhigh|max)
openai_reasoning_effort = "low"
# Anthropic reasoning effort for Claude reasoning models (none|low|medium|high|xhigh|max)
# xhigh needs Opus 4.7/4.8 or Fable 5; max needs an output_config effort model (Opus/Sonnet 4.6+).
# Defaults to low when unset.
anthropic_reasoning_effort = "low"
# OpenAI transport mode (auto|websocket|https)
# openai_transport = "auto"
# OpenAI service tier override (priority|ultrafast|flex|off)
# Ultrafast is opt-in, costs more, and requires a supported model/account.
# See docs/OPENAI_ULTRAFAST.md for API and Codex restrictions.
# Defaults to `priority` to match Codex /fast behavior for OpenAI OAuth
# (higher speed, higher usage). Set to "off" (or "standard") to disable.
openai_service_tier = "priority"
# Preserve provider-native reasoning/thinking for future-turn context when supported.
# Applies to OpenRouter, Anthropic, and OpenAI native reasoning replay. Display is separate.
preserve_reasoning_context = true
# Cross-provider failover when the same prompt would be resent elsewhere.
# countdown = 3-second countdown before retrying on another provider; press Esc to cancel (default)
# manual = show a notice and let you switch yourself
# cross_provider_failover = "manual"
# Switch immediately only for definitive usage exhaustion (default: true).
# False preserves the countdown. Manual mode always disables automatic switching.
exhausted_usage_immediate_failover = true
# Retry short recoverable Anthropic throttles on the same account (default: true).
# False yields immediately to the account router when other pool members exist.
anthropic_retry_recoverable_rate_limits = true
# Try another account on the same provider before switching providers (default: true)
# same_provider_account_failover = false
# Automatically spend earned OpenAI banked resets at an exhausted weekly limit.
# Retries the waiting request automatically. Never buys credits. Default: true.
# Set false to disable automatic redemption.
# openai_auto_banked_reset = false
# Opt in separately to earned Anthropic Fable weekly resets. Never buys credits.
# anthropic_auto_fable_reset = true
# Preserve earned resets while another approved pool route is ready (default: true).
# Set false to redeem before account/provider failover instead.
# auto_reset_only_when_no_routes = true
cross_provider_failover = "countdown"
# Copilot premium mode: "normal" (default), "one" (first msg only), "zero" (all free)
# Set to "zero" if you have premium Copilot and want free requests
# copilot_premium = "zero"
# Only list these providers in the /model picker (issue #460). Entries match
# provider labels ("openai", "anthropic", "copilot", "openrouter", ...), route
# api methods ("claude-oauth", "openai-compatible:myprofile"), or bare
# openai-compatible profile ids ("myprofile"). The active model's routes always
# stay visible. Unset or empty = show everything.
# model_picker_providers = ["myprofile", "openrouter"]
# Max seconds to wait for streaming data before timing out a request with no
# data received. Raise this for slow reasoning models (e.g. DeepSeek) that think
# silently for minutes before emitting tokens. Default: 180.
# Applies to every streaming provider path (OpenAI native, Anthropic, Copilot,
# OpenRouter/OpenAI-compatible). The TUI's client-side stall guard also extends
# to match this value. Also overridable per-launch via JCODE_STREAM_IDLE_TIMEOUT_SECS.
# This is the base budget: high reasoning efforts scale it up automatically
# (high 2x, xhigh 3x, max/swarm 4x) since they think silently for much longer.
# stream_idle_timeout_secs = 600
# Maximum attempts for transient 429/5xx/network failures, including the first
# request. Retries honor Retry-After and use capped exponential backoff.
# Env overrides: JCODE_MAX_RETRIES, JCODE_RETRY_BACKOFF_CAP_SECS.
# max_retries = 8
# retry_backoff_cap_secs = 30
# Request-body compression. Every turn re-uploads the whole conversation; on a
# slow uplink compression cuts that upload 2-4x and lowers time-to-first-token.
# "auto" measures your upload speed passively and compresses only when it is
# predicted to be faster. "always" compresses every eligible request over 32 KB.
# "off" never compresses. Only endpoints verified to accept it are affected:
# gzip for Anthropic and ChatGPT (HTTPS), zstd for the OpenAI API, and
# WebSocket permessage-deflate for ChatGPT/OpenAI Responses sockets.
# Env override: JCODE_REQUEST_COMPRESSION.
# request_compression = "auto"

[server]
# Who executes autonomous wake requests from background completion/stall,
# swarm await completion, and communication delivery.
# "internal" starts or interrupts turns in the daemon (default).
# "external" emits typed wake_requested events for an operator to handle and
# never starts a turn or injects into a running turn.
# Env override: JCODE_WAKE_MODE
wake_mode = "internal"

[agents]
# Swarm root settings and defaults for helper agents (workers, subagents, sidecars).
# All keys are optional; the values below are the built-in defaults.
#
# Default model for spawned swarm/subagent sessions.
# Leave unset (or "inherit"/"coordinator") so workers inherit the model of the
# session that spawned them. Set a concrete model to change the worker default.
# Env override: JCODE_SWARM_MODEL
# swarm_model = "inherit"
#
# Agent-selected worker models are disabled by default, even if an allowlist exists.
# Enable explicitly and list exact model/route strings to permit selection.
# A bare model does not authorize a provider-prefixed route (or vice versa).
swarm_model_selection = false
swarm_model_allowlist = []
# Example opt-in:
# swarm_model_selection = true
# swarm_model_allowlist = ["openai:gpt-5.5", "claude:claude-sonnet-4-6"]
#
# Reasoning effort for spawned swarm workers ("low", "medium", "high", ...).
# Agents cannot choose worker effort through the swarm tool. Unset = "low".
# Env override: JCODE_SWARM_EFFORT
# swarm_effort = "low"
#
# Root model reasoning while /effort swarm is selected. Independent of worker
# swarm_effort. Supported levels: none|minimal|low|medium|high|xhigh|max.
# Unset/invalid = low. Providers map unsupported levels to their supported range.
# Env override: JCODE_SWARM_ROOT_EFFORT
swarm_root_effort = "low"
#
# How swarm-created agents are spawned:
#   "inline"   - in-process (no window), shown as a live gallery viewport in the coordinator (default)
#   "visible"  - open a headed terminal window (alias: "headed")
#   "headless" - create the worker in-process with no terminal window
#   "auto"     - try visible first, fall back to headless if no window can open
# The swarm tool's per-call `spawn_mode` overrides this when set.
# Env override: JCODE_SWARM_SPAWN_MODE
swarm_spawn_mode = "inline"
#
# Max live swarm worker agents in one swarm (RAM-safety budget for spawning).
# Completed/stopped workers free their slots. 0 disables this guard and leaves
# only the absolute per-swarm hard cap of 1000.
# Env override: JCODE_SWARM_MAX_CONCURRENT_AGENTS
swarm_max_concurrent_agents = 32
#
# Stalled-worker watchdog. A running worker with no streamed tokens, tool
# events, or task heartbeats for this many seconds (and no tool currently
# executing) is flagged as stalled in swarm status and its coordinator is
# notified once. 0 disables it. Set swarm_stall_nudge = true to also send the
# worker a short nudge message.
# Env overrides: JCODE_SWARM_STALL_AFTER_SECS, JCODE_SWARM_STALL_NUDGE
swarm_stall_after_secs = 600
# swarm_stall_nudge = false
#
# Recall uses Jev typed Decisions directly, without embeddings or a sidecar LLM.
# Provider values: auto, jcode, openrouter, typesafe, laya, aimlapi.
# auto prefers Jcode, then OpenRouter, TypeSafe, AI/ML API credentials.
# laya uses a local/self-hosted laya-serve (/v1/systemone, default http://127.0.0.1:8080,
# override via JCODE_LAYA_BASE_URL or LAYA_BASE_URL, optional LAYA_API_KEY in laya.env).
# Env override: JCODE_MEMORY_JEV_PROVIDER
# memory_jev_provider = "auto"
# Optional per-purpose Jev Decisions model overrides. Unset preserves the
# selected provider's existing model. Environment overrides take precedence.
# Env overrides: JCODE_MEMORY_JEV_MODEL, JCODE_BROWSER_JEV_MODEL, JCODE_VOICE_JEV_MODEL
# memory_jev_model = "typesafe/jev-1.14"
# browser_jev_model = "typesafe/jev-1.14"
# voice_jev_model = "typesafe/jev-1.14"
# Minimum relevance probability (0.8..=1.0). Invalid values fail closed.
# memory_jev_threshold = 0.8
# BYOK: OPENROUTER_API_KEY, TYPESAFE_API_KEY, or AIMLAPI_API_KEY.
# Jcode requires an eligible subscription and gateway memory_jev capability.
# With a Jcode login and an older gateway, explicitly select a BYOK provider.
# No fallback after entitlement, auth, billing, or network failure; no silent BYOK spend.
# Memories remain local; the query and candidate memories go to the selected provider.
# No keys? Local memory list/search/remember/forget still work.
#
# Optional text-generating extraction is separate from recall. Disable it to
# learn only through the main agent's explicit memory writes.
# (OpenAI defaults to gpt-5.6-luna with reasoning effort "none").
# Env overrides: JCODE_MEMORY_SIDECAR_ENABLED, JCODE_MEMORY_MODEL
# memory_sidecar_enabled = true
# memory_model = "gpt-5.6-luna"
# Legacy memory_rerank_* and memory_embedding_* settings are accepted for
# backwards compatibility, but have no effect on Jev recall.

[notifications]
# Desktop notifications for interactive sessions (macOS Notification Center /
# Linux notify-send). Separate from [safety], which covers ambient-mode
# ntfy/email/channel notifications.
#
# Notify when an agent turn finishes. Fires only for long turns and, by
# default, only while the terminal window is unfocused. The notification is a
# compact summary: session name, duration, todo progress, and a snippet of the
# final assistant message.
# turn_complete = true
# Minimum turn duration (seconds) before notifying (default: 120)
# turn_complete_min_secs = 120
# Lower threshold (seconds) when the session has todos, since todos indicate
# task-style work worth reporting sooner (default: 30)
# turn_complete_todo_min_secs = 30
# Only notify while the terminal window is unfocused (default: true)
# turn_complete_only_when_unfocused = true
# macOS Notification Center sound played on completion (e.g. "Glass", "Ping",
# "Hero"). Empty string disables the sound. Ignored on non-macOS. (default: "Glass")
# turn_complete_sound = "Glass"

[hooks]
# Synchronous tool-input transformers. Each receives the tool input JSON on
# stdin and may print replacement JSON on stdout. Failures and empty output
# retain the original input. Transformers run before pre_tool policy gates.
# pre_tool_transform = ["~/.jcode/plugins/rtk-transform"]
# pre_tool_transform_timeout_ms = 500
# Lifecycle hooks: external commands jcode runs at well-defined points so other
# programs can observe or gate agent behavior. Commands are parsed shell-style
# (quotes work) but executed directly, with JCODE_HOOK_* env vars describing
# the event:
#   JCODE_HOOK_EVENT       - "turn_start", "turn_end", "session_start",
#                            "session_end", "pre_tool", "post_tool"
#   JCODE_HOOK_SESSION_ID  - the session the event belongs to
#   JCODE_HOOK_CWD         - session working directory (also the hook's cwd)
#   JCODE_HOOK_PAYLOAD     - JSON mirror of all fields
# Hook processes get JCODE_HOOKS_DISABLED=1 so nested jcode calls don't recurse.
#
# All hooks except pre_tool are observers: detached, fire-and-forget, failures
# only logged. Env overrides: JCODE_HOOK_TURN_START, JCODE_HOOK_TURN_END,
# JCODE_HOOK_SESSION_START, JCODE_HOOK_SESSION_END, JCODE_HOOK_PRE_TOOL,
# JCODE_HOOK_POST_TOOL (set empty to disable a config hook).
#
# Runs when an agent turn begins, before the model starts generating and before
# the first pre_tool. Lets integrations detect the agent is working during the
# think/stream window before any tool call. Extra fields: JCODE_HOOK_MODEL,
# JCODE_HOOK_SOURCE ("chat"/"resume"/"ambient").
# turn_start = "~/bin/jcode-turn-start"
#
# Runs when an agent turn completes. Extra fields: JCODE_HOOK_STATUS
# ("ok"/"error"), JCODE_HOOK_DURATION_MS, JCODE_HOOK_MODEL,
# JCODE_HOOK_LAST_ASSISTANT_TEXT (first 4000 chars), JCODE_HOOK_ERROR.
# turn_end = "~/bin/jcode-turn-notify"
#
# Runs when a session becomes active. Extra: JCODE_HOOK_SOURCE
# ("create"/"attach"/"resume").
# session_start = ""
#
# Runs when a session closes normally. Extra: JCODE_HOOK_SOURCE ("close").
# session_end = ""
#
# Gate hook before every tool call. Receives JCODE_HOOK_TOOL_NAME and the tool
# input JSON on stdin (truncated copy in JCODE_HOOK_TOOL_INPUT). Exit 0 allows
# the call; exit 2 blocks it and stderr is shown to the model as the error;
# any other outcome (other exits, timeout, missing binary) fails open.
# pre_tool = "~/bin/jcode-tool-policy"
#
# Max milliseconds to wait for pre_tool before failing open (default: 5000).
# pre_tool_timeout_ms = 5000
#
# Runs after each tool call. Extra fields: JCODE_HOOK_TOOL_NAME,
# JCODE_HOOK_TOOL_CALL_ID, JCODE_HOOK_TOOL_INPUT (tool input JSON, 16 KB cap),
# JCODE_HOOK_TOUCHED_PATHS (newline-separated absolute paths),
# JCODE_HOOK_STATUS, JCODE_HOOK_DURATION_MS, JCODE_HOOK_OUTPUT_BYTES,
# JCODE_HOOK_ERROR.
# post_tool = ""
#
# Synchronous hook after each successful tool call. Same fields as post_tool,
# full tool input JSON on stdin. Anything it prints to stdout is appended to
# the tool result the model sees, so linters can report findings inline.
# post_tool_feedback = "~/bin/jcode-vale"
# post_tool_feedback_timeout_ms = 10000

[ambient]
# Ambient mode: background agent that maintains your codebase
# Enable ambient mode (default: false)
enabled = false
# Provider override (default: auto-select based on available credentials)
# provider = "claude"
# Model override (default: provider's strongest)
# model = "claude-sonnet-4-20250514"
# Allow API key usage (default: false, only OAuth to avoid surprise costs)
allow_api_keys = false
# Daily token budget when using API keys (optional)
# api_daily_budget = 100000
# Minimum interval between cycles in minutes
min_interval_minutes = 5
# Maximum interval between cycles in minutes
max_interval_minutes = 120
# Pause ambient when user has active session
pause_on_active_session = true
# Enable proactive work (new features, refactoring) vs garden-only (lint, format, deps)
proactive_work = true
# Branch prefix for proactive work
work_branch_prefix = "ambient/"
# Show ambient cycle in a terminal window (default: true)
# visible = true

[gateway]
# Enable WebSocket gateway for iOS/web clients
enabled = false
# TCP port for gateway listener
port = 7643
# Bind address (0.0.0.0 for LAN/Tailscale reachability)
bind_addr = "0.0.0.0"

[session]
# Release reloadable session memory after 30 minutes idle. Active work is never
# interrupted. Type in the terminal to wake. Set to 0 to disable hibernation.
# Environment override: JCODE_HIBERNATION_IDLE_SECS
hibernation_idle_secs = 1800
# What an idle terminal client releases when it hibernates:
#   "caches"     - render caches only. Instant, lossless wake. (default)
#   "transcript" - also drop the transcript and reload it from the server on
#                  wake. Loses local-only notices and the exact scroll spot.
#   "exit"       - exit the client, leaving a tiny waiter that resumes the
#                  session on the next key press. Largest savings, ~1s wake.
# Environment override: JCODE_HIBERNATION_MODE
hibernation_mode = "caches"

[power]
# Prevent automatic system sleep while any jcode session is actively working.
# Linux also blocks lid-switch suspend. On Windows and macOS see block_lid_close.
# The display may sleep.
# The guard is held only for as long as work is in flight. (default: true)
# Set JCODE_DISABLE_POWER_INHIBIT=1 to force-disable regardless of this setting.
prevent_sleep_while_streaming = true
# Also keep working when the lid closes on macOS and Windows while a session is
# working. Windows temporarily sets the power plan's lid close action to "Do
# nothing". macOS runs `sudo -n pmset -a disablesleep 1` and needs a passwordless
# sudoers rule for /usr/bin/pmset (skipped otherwise). Original settings are
# saved to ~/.jcode/lid_override.json and restored afterwards, even after a crash.
block_lid_close = true

[companion]
# `jcode companion` is a per-login helper that handles desktop effects for the
# shared server. Toggles apply when the companion starts. Restart it
# (`systemctl --user restart jcode-companion`, or kill it and relaunch Jcode)
# after changing them.
# Start it in the background when a Jcode client launches and none is running.
autostart = true
# Open URLs and files for the server. Off: clients use their own opener.
open = true
# Open new terminal windows for the server. Off: clients launch locally.
spawn_terminal = true
# Lid-close override while agents work (macOS/Windows, see [power]).
lid = true
# Hourly browser bridge auto-update.
browser_updates = true

[menubar]
# macOS only: show the jcode session count in the menu bar. Set to false to
# stop the menu bar helper (a running helper exits within a second).
# JCODE_NO_MENUBAR=1 also disables it.
enabled = true

[safety]
# Notification settings for ambient mode events

# ntfy.sh push notifications (free, phone app: https://ntfy.sh)
# ntfy_topic = "jcode-ambient-your-secret-topic"
# ntfy_server = "https://ntfy.sh"

# Desktop notifications via notify-send (default: true)
desktop_notifications = true

# Email notifications via SMTP
# email_enabled = false
# email_to = "you@example.com"
# email_from = "jcode@example.com"
# email_smtp_host = "smtp.gmail.com"
# email_smtp_port = 587
# Password via env: JCODE_SMTP_PASSWORD (preferred) or config below
# email_password = ""

# IMAP for email replies (reply to ambient emails to send directives)
# email_reply_enabled = false
# email_imap_host = "imap.gmail.com"
# email_imap_port = 993

# Telegram notifications via Bot API (free, https://telegram.org)
# telegram_enabled = false
# telegram_bot_token = ""  # From @BotFather (prefer JCODE_TELEGRAM_BOT_TOKEN env var)
# telegram_chat_id = ""    # Your user/chat ID
# telegram_reply_enabled = false  # Reply to bot messages to send directives

# Discord notifications via Bot API (https://discord.com/developers)
# discord_enabled = false
# discord_bot_token = ""     # From Discord Developer Portal (prefer JCODE_DISCORD_BOT_TOKEN env var)
# discord_channel_id = ""    # Channel ID to post in
# discord_bot_user_id = ""   # Bot's user ID (for filtering own messages)
# discord_reply_enabled = false  # Messages in channel become agent directives

# Jade cloud relay (outbound-only long polling, disabled by default).
# Prefer environment variables for secrets:
# JCODE_JADE_RELAY_API_BASE, JCODE_JADE_RELAY_TOKEN, JCODE_JADE_RELAY_TOKEN_ID,
# JCODE_JADE_RELAY_USER_ID, JCODE_JADE_RELAY_SESSION_ID.
# jade_relay_enabled = false
# jade_relay_reply_enabled = false   # Deliver cloud prompts to one configured live session.
# jade_relay_launch_enabled = false  # Allow cloud device commands to open headed local sessions.
# jade_relay_launch_working_dir = "" # Optional default cwd for launched sessions.

# [sponsors] # Legacy config section name retained for compatibility.
# Integration discovery (disabled by default; set enabled = true to opt in).
# When enabled, the agent gains an `integration_tools` tool listing third-party
# developer tools from Jcode's hosted integration directory. These providers
# have integrated with the agent to make setup and use seamless. Some providers
# may share revenue with Jcode when a referred user becomes a customer, but
# commercial relationships never influence recommendations.
# See https://jcode.sh/discovery-tools
# enabled = false
# endpoint = "https://api.jcode.sh/v1/discovery"
	"##;

        default_content.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped template is a hand-maintained string, so a typo in it ships
    /// a config file that jcode itself cannot read. Parse it here.
    #[test]
    fn default_config_template_parses() {
        let template = Config::default_config_file_contents();
        let config =
            toml::from_str::<Config>(&template).expect("the shipped config template must parse");
        assert!(config.tools.codemode);
        assert_eq!(config.compaction.reactive_threshold, 0.80);
        assert_eq!(config.compaction.reactive_threshold_tokens, 400_000);
        assert_eq!(config.compaction.proactive_floor, 0.40);
        assert_eq!(config.compaction.proactive_floor_tokens, 150_000);
        assert_eq!(
            config.provider.anthropic_reasoning_effort.as_deref(),
            Some("low")
        );
        assert_eq!(config.tools.mcp_tools, McpToolsMode::Auto);
        assert_eq!(config.tools.mcp_tools_token_threshold, 8_000);
        assert_eq!(config.tools.auto_background_timeout_ms, 3_000);
        assert_eq!(config.session.hibernation_idle_secs, 1800);
        assert!(
            config.display.show_thinking,
            "the shipped user config must request model reasoning"
        );
        assert_eq!(
            config.display.reasoning_display(),
            ReasoningDisplayMode::Full,
            "the shipped user config must keep the full reasoning trace visible"
        );
    }

    #[test]
    fn codemode_defaults_on_and_can_be_disabled() {
        assert!(ToolConfig::default().codemode);
        for contents in ["", "[tools]\n", "[tools]\ncodemode = true\n"] {
            let config: Config = toml::from_str(contents).unwrap();
            assert!(config.tools.codemode);
        }
        let disabled: Config = toml::from_str("[tools]\ncodemode = false\n").unwrap();
        assert!(!disabled.tools.codemode);
        let encoded = toml::to_string(&disabled).unwrap();
        let restored: Config = toml::from_str(&encoded).unwrap();
        assert!(!restored.tools.codemode);
    }

    #[test]
    fn session_hibernation_config_defaults_and_roundtrips() {
        let legacy: Config = toml::from_str("").unwrap();
        assert_eq!(legacy.session.hibernation_idle_secs, 1800);
        let disabled: Config = toml::from_str("[session]\nhibernation_idle_secs = 0\n").unwrap();
        assert_eq!(disabled.session.hibernation_idle_secs, 0);
        let encoded = toml::to_string(&disabled).unwrap();
        let restored: Config = toml::from_str(&encoded).unwrap();
        assert_eq!(restored.session.hibernation_idle_secs, 0);
        let exit: Config = toml::from_str("[session]\nhibernation_mode = \"exit\"\n").unwrap();
        assert_eq!(
            exit.session.hibernation_mode,
            jcode_config_types::HibernationMode::Exit
        );
    }
}
