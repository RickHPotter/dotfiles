use crate::runner::ContextConfig;
use anyhow::Result;
use std::fs;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing Nerd Fonts to ~/.local/share/fonts/dotfiles...");

    let src_dir = ctx.assets_dir().join("fonts");
    let dst_dir = ctx.home_dir.join(".local").join("share").join("fonts").join("dotfiles");
    ctx.ensure_dir(&dst_dir)?;

    if !ctx.dry_run {
        let mut count = 0usize;
        for entry in fs::read_dir(&src_dir)? {
            let entry = entry?;
            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str())
                && matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf")
                && let Some(name) = path.file_name()
            {
                fs::copy(&path, dst_dir.join(name))?;
                count += 1;
            }
        }
        ctx.log(format!("Copied {count} font files."));
    } else {
        ctx.log(format!("Would copy *.ttf / *.otf from {} to {}", src_dir.display(), dst_dir.display()));
    }

    ctx.run_shell("fc-cache -f")?;
    ctx.log("Fonts installed and font cache refreshed.");
    Ok(())
}
