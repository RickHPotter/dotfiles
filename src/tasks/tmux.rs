use crate::runner::ContextConfig;
use anyhow::Result;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing Tmux Plugin Manager (TPM) and tmux configs...");

    let tpm_dir = ctx.home_dir.join(".tmux").join("plugins").join("tpm");
    ctx.git_clone_fresh("tmux-plugins/tpm", &tpm_dir)?;

    let cfg_dir = ctx.config_files_dir();
    ctx.copy_file(&cfg_dir.join(".tmux.conf"), &ctx.home_dir.join(".tmux.conf"))?;
    ctx.copy_file(
        &cfg_dir.join(".tmux.reset.conf"),
        &ctx.home_dir.join(".tmux.reset.conf"),
    )?;

    ctx.log("Tmux and TPM configured. Press Prefix (Ctrl-A) + I inside tmux to install plugins.");
    Ok(())
}
