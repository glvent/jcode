use super::super::debug;
use anyhow::Result;

pub enum AmbientSubcommand {
    Status,
    Log,
    Trigger,
    Stop,
}

pub async fn run_ambient_command(cmd: AmbientSubcommand) -> Result<()> {
    let debug_cmd = match cmd {
        AmbientSubcommand::Status => "ambient:status",
        AmbientSubcommand::Log => "ambient:log",
        AmbientSubcommand::Trigger => "ambient:trigger",
        AmbientSubcommand::Stop => "ambient:stop",
    };

    debug::run_debug_command(debug_cmd, "", None, None, false).await
}
