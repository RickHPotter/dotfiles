use crate::runner::ContextConfig;
use anyhow::Result;

const BLOCK_START: &str = "# >>> dotfiles >>>";
const BLOCK_END: &str = "# <<< dotfiles <<<";

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing custom bash configuration...");

    let src_dir = ctx.config_files_dir().join("bash");
    let dst_dir = ctx.home_dir.join(".config").join("dotfiles").join("bash");
    ctx.ensure_dir(&dst_dir)?;

    for name in ["aliases.bash", "paths.bash"] {
        ctx.copy_file(&src_dir.join(name), &dst_dir.join(name))?;
    }

    let bashrc = ctx.home_dir.join(".bashrc");
    let block_body = [
        "for _dotfiles_rc in \"$HOME/.config/dotfiles/bash\"/*.bash; do",
        "  [ -r \"$_dotfiles_rc\" ] && source \"$_dotfiles_rc\"",
        "done",
        "unset _dotfiles_rc",
    ]
    .join("\n");

    ctx.upsert_managed_block(&bashrc, BLOCK_START, BLOCK_END, &block_body)?;
    ctx.log("Bash configuration updated (Omarchy defaults preserved).");
    Ok(())
}
