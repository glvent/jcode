use super::*;

impl SelfDevTool {
    pub(super) async fn do_enter(
        &self,
        prompt: Option<String>,
        ctx: &ToolContext,
    ) -> Result<ToolOutput> {
        let repo_dir = Self::resolve_repo_dir(ctx.working_dir.as_deref()).ok_or_else(|| {
            anyhow::anyhow!("Could not find the jcode repository to enter self-dev mode")
        })?;

        let mut inherited_context = false;
        let mut session = {
            let parent_session_id = &ctx.session_id;
            match session::Session::load(parent_session_id) {
                Ok(parent) => {
                    let mut child = session::Session::create(
                        Some(parent_session_id.to_string()),
                        Some("Self-development session".to_string()),
                    );
                    child.replace_messages(parent.messages.clone());
                    child.compaction = parent.compaction.clone();
                    child.model = parent.model.clone();
                    child.provider_key = parent.provider_key.clone();
                    child.route_api_method = parent.route_api_method.clone();
                    child.subagent_model = parent.subagent_model.clone();
                    child.improve_mode = parent.improve_mode;
                    child.autoreview_enabled = parent.autoreview_enabled;
                    child.autojudge_enabled = parent.autojudge_enabled;
                    child.memory_injections = parent.memory_injections.clone();
                    child.replay_events = parent.replay_events.clone();
                    inherited_context = true;
                    child
                }
                Err(err) => {
                    crate::logging::warn(&format!(
                        "Failed to load parent session {} for self-dev enter; starting fresh session: {}",
                        parent_session_id, err
                    ));
                    session::Session::create(None, Some("Self-development session".to_string()))
                }
            }
        };
        session.set_canary("self-dev");
        session.working_dir = Some(repo_dir.display().to_string());
        session.status = session::SessionStatus::Closed;
        session.save_prepared()?;

        let mut output = format!(
            "Created self-dev session {} in {}. Resume with `jcode --resume {} run <message>`.",
            session.id,
            repo_dir.display(),
            session.id
        );
        let mut launched = false;
        let test_mode = Self::is_test_session();
        if let Some(prompt) = prompt {
            if test_mode {
                output.push_str(&format!(
                    "\nSeed prompt captured ({} chars) in test mode.",
                    prompt.chars().count()
                ));
            } else {
                let mut child = tokio::process::Command::new(Self::launch_binary()?)
                    .current_dir(&repo_dir)
                    .args(["--resume", &session.id, "run", "--", &prompt])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?;
                let session_id = session.id.clone();
                tokio::spawn(async move {
                    match child.wait().await {
                        Ok(status) if status.success() => {}
                        Ok(status) => crate::logging::warn(&format!(
                            "Self-dev seed worker for session {session_id} exited with {status}"
                        )),
                        Err(error) => crate::logging::warn(&format!(
                            "Could not wait for self-dev seed worker for session {session_id}: {error}"
                        )),
                    }
                });
                launched = true;
                output.push_str("\nStarted the seed prompt in a headless worker.");
            }
        }
        Ok(ToolOutput::new(output).with_metadata(json!({
            "session_id": session.id, "repo_dir": repo_dir, "launched": launched,
            "test_mode": test_mode, "inherited_context": inherited_context
        })))
    }
}
