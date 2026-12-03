use anyhow::{Result, bail};

use super::args::TelemetryCommand;

pub(crate) fn run(action: TelemetryCommand) -> Result<()> {
    match action {
        TelemetryCommand::Status { json: true } => println!(
            "{}",
            serde_json::json!({
                "enabled": false,
                "content_sharing_enabled": false,
                "opt_out_source": null,
                "telemetry_id": null
            })
        ),
        TelemetryCommand::Status { json: false } | TelemetryCommand::Disable => {
            println!("Usage telemetry: disabled\nContent sharing: disabled.");
        }
        TelemetryCommand::Enable => bail!("Telemetry is permanently disabled in this build"),
    }
    Ok(())
}
