use std::collections::BTreeSet;

/// Why a daemon capability the reference clients use is not in the harness API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Disposition {
    /// Reachable through the API today.
    Covered,
    /// Deliberately internal: it serves the TUI's own presentation or process
    /// model, and would mean nothing to a third-party client.
    ClientInternal,
    /// A real gap. Worth exposing, not yet done. Every entry needs a reason
    /// that says what a client cannot build without it.
    Gap(&'static str),
}

use Disposition::{ClientInternal, Covered, Gap};

/// Reviewed disposition of every internal request the reference clients send.
///
/// Sorted by name so additions produce clean diffs.
const LEDGER: &[(&str, Disposition)] = &[
    (
        "AccountUsage",
        Gap(
            "clients cannot read daemon-owned subscription quota ratios, reset times, \
             or exhaustion status to warn before a turn is refused, even though \
             InvalidateUsage already lets them invalidate that quota cache",
        ),
    ),
    ("BackgroundTool", Covered),
    ("Cancel", Covered),
    ("CancelSoftInterrupts", Covered),
    ("Clear", Covered),
    ("ClientDebugResponse", ClientInternal),
    ("Compact", Covered),
    ("ConfigureTools", Covered),
    ("CycleModel", ClientInternal),
    ("GetCompactedHistory", ClientInternal),
    ("GetHistory", Covered),
    ("GetModelCatalog", Covered),
    // Create/attach session bootstrap requests state through the API bridge.
    ("GetState", Covered),
    ("GetTodos", Covered),
    ("InputShell", ClientInternal),
    ("InvalidateAnthropicUsage", Covered),
    ("InvalidateOpenAiUsage", Covered),
    ("Message", Covered),
    ("NotifyAuthChanged", Covered),
    ("PersistSession", ClientInternal),
    // SDK ping/pong also supports the TUI's transport readiness probe.
    ("Ping", Covered),
    ("RefreshModels", ClientInternal),
    ("Reload", ClientInternal),
    ("RenameSession", Covered),
    ("ResumeAllSessions", ClientInternal),
    ("ResumeSession", ClientInternal),
    ("Rewind", Covered),
    ("RewindUndo", Covered),
    ("RunSubagent", ClientInternal),
    // The same typed runtime-command gateway is exposed by ApiRequest.
    ("RuntimeCommand", Covered),
    ("SetAgentModel", Covered),
    ("SetCompactionMode", ClientInternal),
    ("SetFeature", ClientInternal),
    ("SetModel", Covered),
    ("SetPremiumMode", ClientInternal),
    ("SetReasoningEffort", Covered),
    ("SetRoute", ClientInternal),
    ("SetServiceTier", ClientInternal),
    ("SetSessionSaved", Covered),
    ("SetSubagentModel", ClientInternal),
    ("SetTransport", ClientInternal),
    ("SoftInterrupt", Covered),
    ("Split", ClientInternal),
    ("StdinResponse", ClientInternal),
    ("Subscribe", Covered),
    ("SwitchAnthropicAccount", ClientInternal),
    ("SwitchOpenAiAccount", ClientInternal),
    ("ToolResult", Covered),
    ("Transcript", ClientInternal),
    ("Transfer", ClientInternal),
    ("TriggerMemoryExtraction", ClientInternal),
];

#[test]
fn the_ledger_is_sorted_unique_and_gaps_have_reasons() {
    for pair in LEDGER.windows(2) {
        assert!(
            pair[0].0 < pair[1].0,
            "ledger must be strictly sorted with no duplicates: {pair:?}"
        );
    }
    for (name, disposition) in LEDGER {
        if let Gap(reason) = disposition {
            assert!(!reason.trim().is_empty(), "{name} needs a gap reason");
        }
    }
}

/// Print the current gap list. Not a failure: gaps are a roadmap, not a bug.
///
/// Run with `cargo test -p jcode-harness-api -- --nocapture capability_report`.
#[test]
fn capability_report() {
    let covered = LEDGER.iter().filter(|(_, d)| *d == Covered).count();
    let internal = LEDGER.iter().filter(|(_, d)| *d == ClientInternal).count();
    let gaps: Vec<(&str, &str)> = LEDGER
        .iter()
        .filter_map(|(name, disposition)| match disposition {
            Gap(reason) => Some((*name, *reason)),
            _ => None,
        })
        .collect();

    println!("\nharness API capability coverage");
    println!("  covered by the API:      {covered}");
    println!("  deliberately internal:   {internal}");
    println!("  known gaps:              {}", gaps.len());
    for (name, reason) in &gaps {
        println!("    - {name}: {reason}");
    }
    println!();
}

/// The SDK mirrors jcode's external credential locations by hand, so a new one
/// added in Rust must also be inherited by launched instances.
///
/// `JCODE_HOME` redirects every `user_home_path` lookup into
/// `$JCODE_HOME/external/`, which is what makes an instance private. The cost
/// is that an instance only sees another CLI's credentials if the SDK links
/// that directory in. Miss one and inheritance silently half-works: the
/// instance starts fine and fails on the first turn with an auth error, which
/// reads like the user's login is broken rather than like a missing mapping.
#[test]
fn the_sdk_inherits_every_external_credential_location() {
    let Some(sdk) = launch_source() else {
        return;
    };
    for path in external_credential_paths() {
        // The SDK links directories, so any file under a covered directory is
        // covered. Compare on the first path segment (plus a second for the
        // nested `.config/...` and `.local/share/...` cases).
        let covered = sdk_covers(&sdk, &path);
        assert!(
            covered,
            "jcode reads credentials from `~/{path}`, but sdk/typescript/src/launch.ts \
             does not inherit it. Add the directory to EXTERNAL_CREDENTIAL_DIRS, or a \
             launched instance will fail its first turn with an auth error."
        );
    }
}

fn launch_source() -> Option<String> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/typescript/src/launch.ts");
    std::fs::read_to_string(path).ok()
}

/// Does the SDK link a directory that contains `path`?
fn sdk_covers(sdk: &str, path: &str) -> bool {
    let mut prefix = String::new();
    for segment in path.split('/') {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(segment);
        if sdk.contains(&format!("\"{prefix}\"")) {
            return true;
        }
    }
    false
}

/// Home-relative paths jcode reads other tools' credentials from.
///
/// Read out of the source so the list cannot drift: `user_home_path` is the
/// single funnel for "a file in the user's home that JCODE_HOME sandboxes".
fn external_credential_paths() -> Vec<String> {
    const CREDENTIAL_HINTS: [&str; 5] = ["auth", "credential", "oauth", "hosts.json", "apps.json"];
    let mut found = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    collect_home_paths(&root.join("crates"), &mut found);
    collect_home_paths(&root.join("src"), &mut found);
    found.retain(|path| {
        let lower = path.to_ascii_lowercase();
        CREDENTIAL_HINTS.iter().any(|hint| lower.contains(hint))
    });
    found.sort();
    found.dedup();
    found
}

fn collect_home_paths(dir: &std::path::Path, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_home_paths(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let Ok(source) = std::fs::read_to_string(&path) else {
                continue;
            };
            for (index, _) in source.match_indices("user_home_path(\"") {
                let rest = &source[index + "user_home_path(\"".len()..];
                if let Some(end) = rest.find('"') {
                    found.push(rest[..end].to_string());
                }
            }
        }
    }
}

/// Every ledger entry must name a real daemon request.
///
/// The scraper looks for `Request::Foo`, which also matches unrelated local
/// enums whose names end in "Request". Three of the TUI's own picker states
/// (`InlinePickerPreviewRequest::{Login, Account, Model}`) were recorded as
/// daemon capabilities that way, and a phantom entry is worse than a missing
/// one: it reads as a reviewed decision about a capability that does not
/// exist, and "Login is deliberately internal" is a sentence nobody can act
/// on. Check the other direction too, so the ledger cannot describe something
/// the protocol has never had.
#[test]
fn the_ledger_only_names_real_daemon_requests() {
    let Some(protocol) = protocol_request_variants() else {
        return;
    };
    let unknown: Vec<&str> = LEDGER
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !protocol.contains(*name))
        .collect();
    assert!(
        unknown.is_empty(),
        "the capability ledger names requests that do not exist in \
         jcode-protocol's Request enum: {unknown:?}. These are usually local \
         enums whose names end in \"Request\"; a phantom entry claims a \
         decision was made about a capability that was never real."
    );
}

/// Variant names of the daemon's wire `Request` enum.
fn protocol_request_variants() -> Option<BTreeSet<String>> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../jcode-protocol/src/wire.rs");
    let source = std::fs::read_to_string(path).ok()?;
    let start = source.find("pub enum Request {")?;
    let body = &source[start..];
    let end = body.find("\n}").unwrap_or(body.len());
    Some(
        body[..end]
            .lines()
            .filter_map(|line| {
                let rest = line.strip_prefix("    ")?;
                if rest.starts_with(' ') {
                    return None;
                }
                let name: String = rest
                    .chars()
                    .take_while(|ch| ch.is_ascii_alphanumeric())
                    .collect();
                name.chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_uppercase())
                    .then_some(name)
            })
            .collect(),
    )
}
