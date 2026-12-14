use crate::runner::ContextConfig;
use anyhow::Result;
use std::fs;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing HazyVim and Neovim language tooling...");

    let nvim_cfg = ctx.home_dir.join(".config").join("nvim");
    let nvim_data = ctx.home_dir.join(".local").join("share").join("nvim");
    if nvim_data.exists() {
        ctx.log(format!("rm -rf {}", nvim_data.display()));
        if !ctx.dry_run {
            fs::remove_dir_all(&nvim_data)?;
        }
    }
    ctx.git_clone_fresh("RickHPotter/hazyvim.nvim", &nvim_cfg)?;

    ctx.log("Setting up Ruby LSP gems via mise...");
    ctx.run_shell("mise exec -- gem install --silent solargraph neovim bundler")?;

    ctx.log("Setting up JavaScript LSP packages via nvm...");
    ctx.run_shell(
        r#"export NVM_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/nvm"; [ -s "$NVM_DIR/nvm.sh" ] || export NVM_DIR="$HOME/.nvm"; . "$NVM_DIR/nvm.sh" && npm install -g neovim diagnostic-languageserver @olrtg/emmet-language-server"#,
    )?;

    ctx.log("Setting up Go formatting/LSP tools via mise...");
    ctx.run_shell("mise exec -- go install mvdan.cc/gofumpt@latest")?;
    ctx.run_shell("mise exec -- go install github.com/incu6us/goimports-reviser/v3@latest")?;
    ctx.run_shell("mise exec -- go install github.com/segmentio/golines@latest")?;

    ctx.log("Setting up Rust analyzer and lldb...");
    ctx.run_shell("mise exec -- rustup -q component add rust-analyzer")?;
    ctx.run_shell("sudo pacman -S --needed --noconfirm lldb")?;

    ctx.log("Neovim (HazyVim + LSPs) setup complete.");
    Ok(())
}
