use crate::runner::ContextConfig;
use anyhow::{Result, bail};

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Checking mise availability...");
    if !ctx.dry_run && ctx.run_shell_capture("command -v mise").is_err() {
        bail!("mise is not installed. On Omarchy, mise should be preinstalled at /usr/bin/mise.");
    }

    ctx.log("Installing and activating Ruby, Go, and Rust globally via mise...");
    ctx.run_shell("mise use -g ruby@latest go@latest rust@latest")?;
    ctx.log("Mise tools configured successfully.");
    Ok(())
}
