use crate::safety::{SafetySystem, record_permission_via_file};
use anyhow::Result;
use std::io::{self, Write};

pub fn run_permissions() -> Result<()> {
    let system = SafetySystem::new();
    let expired = system.expire_dead_session_requests("permissions_cli")?;
    if !expired.is_empty() {
        println!("Expired {} stale permission requests.", expired.len());
    }
    let requests = system.pending_requests();
    if requests.is_empty() {
        println!("No pending permission requests.");
    }
    for request in requests {
        println!("{}", serde_json::to_string_pretty(&request)?);
        loop {
            eprint!("Approve, deny [reason], skip, or quit? ");
            io::stderr().flush()?;
            let mut answer = String::new();
            if io::stdin().read_line(&mut answer)? == 0 {
                return Ok(());
            }
            let (action, reason) = answer.trim().split_once(' ').unwrap_or((answer.trim(), ""));
            match action {
                "approve" | "deny" => record_permission_via_file(
                    &request.id,
                    action == "approve",
                    "permissions_cli",
                    (!reason.is_empty()).then(|| reason.to_owned()),
                )?,
                "skip" | "" => {}
                "quit" => return Ok(()),
                _ => continue,
            }
            break;
        }
    }
    Ok(())
}
