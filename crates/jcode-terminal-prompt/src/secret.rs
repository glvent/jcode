use anyhow::Result;
use std::io::{self, IsTerminal};

/// Read one credential without echoing terminal input.
pub fn read_secret_line() -> Result<String> {
    let input = if io::stdin().is_terminal() {
        let config = rpassword::ConfigBuilder::new()
            .password_feedback_mask('*')
            .output_writer(io::stderr());
        #[cfg(unix)]
        let config = config.input_file_path("/dev/stdin");
        rpassword::read_password_with_config(config.build())?
    } else {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        line
    };
    Ok(input.trim().to_owned())
}

#[cfg(all(test, unix))]
#[path = "secret_pty_tests.rs"]
mod pty_tests;
