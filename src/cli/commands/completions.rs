//! Shell completions generation command

use crate::cli::args::Cli;
use crate::utils::Result;
use clap::CommandFactory;
use clap_complete::Shell;
use std::io;

/// Execute the completions command
///
/// # Arguments
///
/// * `shell` - The shell to generate completions for
///
/// # Errors
///
/// Returns an error if completion generation fails
pub fn execute(shell: Shell) -> Result<()> {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();

    clap_complete::generate(shell, &mut cmd, name, &mut io::stdout());

    Ok(())
}
