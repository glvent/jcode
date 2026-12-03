#![cfg_attr(test, allow(clippy::await_holding_lock))]

use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;

use crate::build;

use super::output;

pub use jcode_selfdev_types::CLIENT_SELFDEV_ENV;
pub use jcode_selfdev_types::client_selfdev_requested;

const JCODE_REPO_URL: &str = "https://github.com/glvent/jcode.git";

fn selfdev_clone_dir() -> Result<PathBuf> {
    Ok(crate::storage::jcode_dir()?.join("source").join("jcode"))
}

fn resolve_or_clone_repo_dir() -> Result<PathBuf> {
    if let Some(repo_dir) = build::get_repo_dir() {
        return Ok(repo_dir);
    }

    let repo_dir = selfdev_clone_dir()?;
    if repo_dir.exists() {
        if build::is_jcode_repo(&repo_dir) {
            return Ok(repo_dir);
        }

        anyhow::bail!(
            "Self-dev source directory exists but is not a jcode repository: {}\n\
             Move it aside or clone {} there, then retry.",
            repo_dir.display(),
            JCODE_REPO_URL
        );
    }

    let parent = repo_dir
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid self-dev clone path: {}", repo_dir.display()))?;
    std::fs::create_dir_all(parent)?;

    output::stderr_info(format!(
        "No local jcode checkout found; cloning self-dev source into {}...",
        repo_dir.display()
    ));

    let status = Command::new("git")
        .arg("clone")
        .arg(JCODE_REPO_URL)
        .arg(&repo_dir)
        .status()
        .map_err(|e| anyhow::anyhow!("Failed to run git clone for self-dev source: {e}"))?;

    if !status.success() {
        anyhow::bail!(
            "Failed to clone self-dev source from {} into {} (git exited with {}).\n\
             Clone it manually with: git clone {} {}",
            JCODE_REPO_URL,
            repo_dir.display(),
            status,
            JCODE_REPO_URL,
            repo_dir.display()
        );
    }

    if !build::is_jcode_repo(&repo_dir) {
        anyhow::bail!(
            "Cloned self-dev source is not a valid jcode repository: {}",
            repo_dir.display()
        );
    }

    Ok(repo_dir)
}

pub fn run_self_dev(should_build: bool) -> Result<()> {
    anyhow::ensure!(
        should_build,
        "use jcode self-dev --build to build the current checkout"
    );
    let repo_dir = resolve_or_clone_repo_dir()?;
    crate::env::set_var("JCODE_REPO_DIR", &repo_dir);

    let source = build::current_source_state(&repo_dir)?;
    let prerelease = build::linux_prerelease_candidate(&repo_dir, &source);
    let build = build::selfdev_build_command(&repo_dir);
    output::stderr_info(format!("Building with {}...", build.display));

    build::run_selfdev_build(&repo_dir)?;
    build::ensure_source_state_matches(&repo_dir, &source)?;

    build::publish_local_current_build_for_source(&repo_dir, &source)?;
    if prerelease {
        build::dispatch_linux_prerelease(&repo_dir, &source, None);
    }

    output::stderr_info("✓ Build complete; updated current launcher");
    Ok(())
}

#[cfg(test)]
#[path = "selfdev_tests.rs"]
mod selfdev_tests;
