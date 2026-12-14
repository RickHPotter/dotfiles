use crate::runner::ContextConfig;
use anyhow::Result;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing NVM and latest LTS Node.js...");
    ctx.run_shell("PROFILE=/dev/null bash -c 'curl -fsSL https://raw.githubusercontent.com/nvm-sh/nvm/master/install.sh | bash'")?;
    ctx.run_shell(
        r#"export NVM_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/nvm"; [ -s "$NVM_DIR/nvm.sh" ] || export NVM_DIR="$HOME/.nvm"; . "$NVM_DIR/nvm.sh" && nvm install --lts"#,
    )?;
    ctx.log("NVM and Node.js installed successfully.");
    Ok(())
}
