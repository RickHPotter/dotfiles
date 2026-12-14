use crate::runner::ContextConfig;
use anyhow::Result;
use std::path::PathBuf;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing and configuring Touchcursor...");

    let tmp_dir = PathBuf::from("/tmp/touchcursor-linux");
    ctx.git_clone_fresh("donniebreve/touchcursor-linux", &tmp_dir)?;
    ctx.run_shell(&format!("cd \"{}\" && make && printf 'n\\n' | make install", tmp_dir.display()))?;
    ctx.run_shell(&format!("rm -rf \"{}\"", tmp_dir.display()))?;

    let cfg_dst_dir = ctx.home_dir.join(".config").join("touchcursor");
    ctx.ensure_dir(&cfg_dst_dir)?;
    ctx.copy_file(
        &ctx.config_files_dir().join("touchcursor.conf"),
        &cfg_dst_dir.join("touchcursor.conf"),
    )?;

    ctx.run_shell("systemctl --user daemon-reload && systemctl --user enable --now touchcursor.service && systemctl --user restart touchcursor.service")?;
    ctx.log("Touchcursor installed and service enabled.");
    Ok(())
}
