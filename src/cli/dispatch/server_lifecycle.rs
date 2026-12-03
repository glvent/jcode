use super::*;
use crate::startup_profile;

pub(crate) async fn server_is_running() -> bool {
    server_is_running_at(&server::socket_path()).await
}

pub(super) async fn wait_for_existing_reload_server(context: &str) -> bool {
    if let Some(state) = server::recent_reload_state(std::time::Duration::from_secs(30)) {
        match state.phase {
            server::ReloadPhase::Starting => {
                crate::logging::info(&format!(
                    "Reload state=starting during {}; waiting for existing server to return",
                    context
                ));
                return wait_for_reloading_server().await;
            }
            server::ReloadPhase::Failed => {
                crate::logging::warn(&format!(
                    "Reload state=failed during {} on {}: {}; recent_state={}",
                    context,
                    server::socket_path().display(),
                    state
                        .detail
                        .unwrap_or_else(|| "unknown reload failure".to_string()),
                    server::reload_state_summary(std::time::Duration::from_secs(60))
                ));
            }
            server::ReloadPhase::SocketReady => {}
        }
    }

    false
}

pub(crate) async fn wait_for_reloading_server() -> bool {
    match server::await_reload_handoff(&server::socket_path(), std::time::Duration::from_secs(30))
        .await
    {
        server::ReloadWaitStatus::Ready => true,
        server::ReloadWaitStatus::Failed(detail) => {
            crate::logging::warn(&format!(
                "Reload handoff failed while waiting for server on {}: {}; recent_state={}",
                server::socket_path().display(),
                detail.unwrap_or_else(|| "unknown reload failure".to_string()),
                server::reload_state_summary(std::time::Duration::from_secs(60))
            ));
            false
        }
        server::ReloadWaitStatus::Idle => false,
        server::ReloadWaitStatus::Waiting { .. } => false,
    }
}

pub(super) async fn server_is_running_at(path: &std::path::Path) -> bool {
    // Check liveness before performing a protocol handshake. On Windows the
    // named pipe may be busy while another client is connecting; that already
    // proves a daemon exists, while a handshake connect can otherwise wait in
    // the transport's ERROR_PIPE_BUSY retry loop and block server startup.
    server::has_live_listener(path).await || server::is_server_ready(path).await
}

#[cfg(unix)]
pub(super) fn spawn_lock_path(socket_path: &std::path::Path) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{}.spawning", socket_path.display()))
}

#[cfg(unix)]
pub(super) struct SpawnLockGuard {
    _file: std::fs::File,
    path: std::path::PathBuf,
}

#[cfg(unix)]
impl Drop for SpawnLockGuard {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            crate::logging::warn(&format!(
                "Cannot remove spawn lock {}: {error}",
                self.path.display()
            ));
        }
    }
}

#[cfg(unix)]
pub(super) fn try_acquire_spawn_lock(path: &std::path::Path) -> Result<Option<SpawnLockGuard>> {
    use std::fs::OpenOptions;
    use std::os::fd::AsRawFd;

    // The client acquires this lock before the daemon creates its socket directory.
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).with_context(|| {
            format!(
                "Failed to create JCode runtime directory {}",
                parent.display()
            )
        })?;
    }
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    let fd = file.as_raw_fd();
    let ret = unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) };
    if ret == 0 {
        Ok(Some(SpawnLockGuard {
            _file: file,
            path: path.to_path_buf(),
        }))
    } else {
        Ok(None)
    }
}

#[cfg(unix)]
pub(super) async fn acquire_spawn_lock_or_wait(
    socket_path: &std::path::Path,
) -> Result<Option<SpawnLockGuard>> {
    let lock_path = spawn_lock_path(socket_path);
    let wait_start = std::time::Instant::now();
    let wait_timeout = std::time::Duration::from_secs(10);
    let mut announced_wait = false;

    loop {
        if let Some(lock) = try_acquire_spawn_lock(&lock_path)? {
            return Ok(Some(lock));
        }

        if server_is_running_at(socket_path).await {
            return Ok(None);
        }

        if !announced_wait {
            output::stderr_info("Another client is starting the server, waiting...");
            announced_wait = true;
        }

        if wait_start.elapsed() >= wait_timeout {
            anyhow::bail!(
                "Timed out waiting for another client to start server at {}",
                socket_path.display()
            );
        }

        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}

pub(crate) async fn spawn_server(
    provider_choice: &ProviderChoice,
    model: Option<&str>,
    provider_profile: Option<&str>,
) -> Result<()> {
    spawn_server_with_executable(provider_choice, model, provider_profile, None).await
}

/// Lifecycle of a spawned `jcode serve` child.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ServerLifetime {
    /// The long-lived shared daemon: survives this process and serves later
    /// clients.
    #[default]
    Shared,
    /// A server owned by this process: `jcode serve --temporary-server
    /// --owner-pid <pid>` self-destructs once the owner exits, so a one-shot
    /// run leaves no daemon behind.
    OwnedByThisProcess,
}

pub(super) async fn spawn_server_with_executable(
    provider_choice: &ProviderChoice,
    model: Option<&str>,
    provider_profile: Option<&str>,
    executable: Option<std::path::PathBuf>,
) -> Result<()> {
    spawn_server_with_lifetime(
        provider_choice,
        model,
        provider_profile,
        executable,
        ServerLifetime::Shared,
    )
    .await
}

/// Start an ephemeral server owned by this process on the socket it dials.
///
/// Headless `jcode run` runs its agent in-process, so `--socket X` selects a
/// path that nothing ever binds and the `swarm` tool has no server to talk to
/// (issue #1748). This gives that run a server for as long as it lives: the
/// child is marked `--temporary-server --owner-pid <our pid>`, so it shuts
/// itself down within seconds of the run exiting.
///
/// The current executable is used deliberately instead of the shared-server
/// update candidate: a run started from a locally built binary must be served
/// by that same binary, or `--socket`-isolated self-dev checks would silently
/// measure the installed build (see AGENTS.md, "Verifying a change at
/// runtime").
pub(crate) async fn spawn_owned_server(
    provider_choice: &ProviderChoice,
    model: Option<&str>,
    provider_profile: Option<&str>,
) -> Result<()> {
    spawn_server_with_lifetime(
        provider_choice,
        model,
        provider_profile,
        Some(std::env::current_exe().context("Cannot locate executable for owned server")?),
        ServerLifetime::OwnedByThisProcess,
    )
    .await
}

/// Let a headless one-shot `jcode run` start a server on demand.
///
/// `jcode run` hosts its agent in-process, so there is no server for tools
/// that need one. Registering the spawner here (rather than at startup) keeps
/// it to the `run` command: interactive and client launches already bootstrap
/// a daemon through their own paths. Nothing is started by registering. The
/// first tool that cannot reach a server triggers the spawn, so runs that never
/// use `swarm` keep their current startup cost.
///
/// Which server gets started follows the dialed socket:
///
/// - Shared socket (no `--socket`): the long-lived daemon, exactly as
///   `jcode server start` or a TUI launch would start it. An ephemeral server
///   here would squat the path every later client uses and then vanish with
///   this run.
/// - Custom `--socket`: a server owned by this run. The caller asked for an
///   isolated socket, so nobody else is waiting on it, and the run must not
///   leave a daemon behind on a one-off path.
pub(super) fn register_on_demand_server_spawner_for_run(
    provider_choice: ProviderChoice,
    model: Option<String>,
    provider_profile: Option<String>,
) {
    crate::server_spawn::register_on_demand_server_spawner(Box::new(move || {
        let model = model.clone();
        let provider_profile = provider_profile.clone();
        Box::pin(async move {
            let model = model.as_deref();
            let provider_profile = provider_profile.as_deref();
            if server::socket_path_is_custom() {
                spawn_owned_server(&provider_choice, model, provider_profile).await
            } else {
                spawn_server(&provider_choice, model, provider_profile).await
            }
        })
    }));
}

/// The `serve` subcommand argv for a spawned server of the given lifetime.
///
/// Split out so the contract with `Command::Serve` is testable without
/// starting a process.
pub(super) fn serve_subcommand_args(lifetime: ServerLifetime, owner_pid: u32) -> Vec<String> {
    let mut args = vec!["serve".to_string()];
    if lifetime == ServerLifetime::OwnedByThisProcess {
        args.push("--temporary-server".to_string());
        args.push("--owner-pid".to_string());
        args.push(owner_pid.to_string());
    }
    args
}

pub(super) async fn spawn_server_with_lifetime(
    provider_choice: &ProviderChoice,
    model: Option<&str>,
    provider_profile: Option<&str>,
    executable: Option<std::path::PathBuf>,
    lifetime: ServerLifetime,
) -> Result<()> {
    let socket_path = server::socket_path();
    if server_is_running_at(&socket_path).await {
        startup_profile::mark("server_ready");
        return Ok(());
    }

    // The reload marker describes the shared daemon's handoff. An owned server
    // has no predecessor to wait for, and waiting on a marker written by the
    // shared daemon would stall this run for the handoff timeout.
    let awaits_reload_handoff = lifetime == ServerLifetime::Shared;

    if awaits_reload_handoff && wait_for_existing_reload_server("server spawn").await {
        startup_profile::mark("server_ready");
        return Ok(());
    }

    #[cfg(unix)]
    let _spawn_lock = acquire_spawn_lock_or_wait(&socket_path).await?;

    if server_is_running_at(&socket_path).await {
        startup_profile::mark("server_ready");
        return Ok(());
    }

    if awaits_reload_handoff && wait_for_existing_reload_server("server spawn after lock").await {
        startup_profile::mark("server_ready");
        return Ok(());
    }

    startup_profile::mark("server_spawn_start");
    match lifetime {
        ServerLifetime::Shared => output::stderr_info("Starting server..."),
        ServerLifetime::OwnedByThisProcess => output::stderr_info(format!(
            "Starting a temporary server on {} for this run...",
            socket_path.display()
        )),
    }
    let client_requested_selfdev = selfdev::client_selfdev_requested();
    let exe = executable
        .or_else(|| {
            build::shared_server_update_candidate(client_requested_selfdev).map(|(path, _)| path)
        })
        .map(Ok)
        .unwrap_or_else(std::env::current_exe)
        .context("Could not determine executable path for server spawn")?;
    let mut cmd = ProcessCommand::new(&exe);
    cmd.env_remove(selfdev::CLIENT_SELFDEV_ENV);
    if client_requested_selfdev {
        cmd.env("JCODE_DEBUG_CONTROL", "1");
    }
    cmd.arg("--provider").arg(provider_choice.as_arg_value());
    // The interactive TUI owns first-run onboarding/login. Let the spawned
    // server boot with a deferred (credential-less) provider when nothing is
    // configured yet, instead of bailing; the TUI activates a provider via the
    // in-TUI `/login` flow. See init_provider_with_options.
    cmd.env("JCODE_DEFERRED_AUTH_BOOTSTRAP", "1");
    if let Some(provider_profile) = provider_profile {
        cmd.arg("--provider-profile").arg(provider_profile);
    }
    if let Some(model) = model {
        cmd.arg("--model").arg(model);
    }
    cmd.args(serve_subcommand_args(lifetime, std::process::id()));
    cmd.stdout(Stdio::null()).stderr(Stdio::piped());

    #[cfg(unix)]
    {
        let _child = server::spawn_server_notify(&mut cmd).await?;
        startup_profile::mark("server_ready");
    }
    #[cfg(not(unix))]
    {
        use std::io::Read;

        let mut child = cmd.spawn()?;
        let start = std::time::Instant::now();
        // Windows server bootstrap can legitimately take tens of seconds on
        // slow hosts (auth preflights + provider init were observed at 15-60s
        // on a Windows Server VPS, issue #503). The child's liveness is
        // checked every poll, so a generous budget only delays the error for
        // a genuinely hung server, while a crashed server still fails fast
        // with its stderr.
        let timeout = std::time::Duration::from_secs(120);
        while start.elapsed() < timeout {
            if server::has_live_listener(&socket_path).await {
                startup_profile::mark("server_ready");
                return Ok(());
            }

            if let Some(status) = child.try_wait()? {
                let mut stderr = String::new();
                if let Some(mut pipe) = child.stderr.take() {
                    if let Err(error) = pipe.read_to_string(&mut stderr) {
                        crate::logging::warn(&format!("Cannot read failed server stderr: {error}"));
                    }
                }
                let detail = stderr.trim();
                if detail.is_empty() {
                    anyhow::bail!("Server exited before becoming ready (status: {})", status);
                }
                anyhow::bail!(
                    "Server exited before becoming ready (status: {}). {}",
                    status,
                    detail
                );
            }

            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }

        anyhow::bail!(
            "Timed out waiting for server to become ready at {} after {}ms",
            server::socket_path().display(),
            timeout.as_millis()
        );
    }

    #[cfg(unix)]
    Ok(())
}

/// True when the shared server accepts a fresh connection and answers a ping.
///
/// A Ping is a one-shot control request, so sending it over the held keepalive
/// connection would make the server close that connection after replying.
/// Probe through a short-lived client instead.
pub(super) async fn keepalive_server_answers_ping() -> bool {
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        let mut probe = server::Client::connect().await?;
        probe.ping().await
    })
    .await
    .is_ok_and(|result| result.unwrap_or(false))
}

pub(super) async fn run_server_keepalive(
    provider_choice: &ProviderChoice,
    model: Option<&str>,
    provider_profile: Option<&str>,
) -> Result<()> {
    let mut owner_closed = tokio::task::spawn_blocking(|| {
        let mut stdin = std::io::stdin();
        let mut buffer = [0u8; 256];
        loop {
            match std::io::Read::read(&mut stdin, &mut buffer) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
        }
    });
    let mut client: Option<server::Client> = None;
    let mut first_attempt = true;
    let mut unhealthy_server_hold_skip = false;

    loop {
        let delay = if first_attempt {
            first_attempt = false;
            std::time::Duration::ZERO
        } else if client.is_some() {
            std::time::Duration::from_secs(30)
        } else {
            std::time::Duration::from_secs(1)
        };
        tokio::select! {
            _ = &mut owner_closed => return Ok(()),
            _ = tokio::time::sleep(delay) => {
                if client.is_some() {
                    if keepalive_server_answers_ping().await {
                        continue;
                    }
                    // Release the hold before anything else. A server that has
                    // a listener but no longer answers must not be pinned: the
                    // held connection is what kept such zombies alive for days
                    // (issue #1887). Without it the server's idle exit can run.
                    client = None;
                    unhealthy_server_hold_skip = true;
                }
                if !server::has_live_listener(&server::socket_path()).await {
                    unhealthy_server_hold_skip = false;
                    if spawn_server(provider_choice, model, provider_profile).await.is_err() {
                        continue;
                    }
                } else if unhealthy_server_hold_skip {
                    // Give the unresponsive server one full interval with no
                    // hold so it can idle-exit before we probe it again.
                    unhealthy_server_hold_skip = false;
                    continue;
                }
                if keepalive_server_answers_ping().await
                    && let Ok(connected) = server::Client::connect().await
                {
                    client = Some(connected);
                }
            }
        }
    }
}
