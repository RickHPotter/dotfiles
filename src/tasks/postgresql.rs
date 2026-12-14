use crate::runner::ContextConfig;
use anyhow::Result;

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing and configuring PostgreSQL (Arch/Omarchy)...");

    ctx.run_shell("sudo pacman -S --needed --noconfirm postgresql")?;

    let initialized = ctx
        .run_shell("sudo test -f /var/lib/postgres/data/PG_VERSION")
        .is_ok();
    if !initialized {
        ctx.log("Initializing PostgreSQL data directory...");
        ctx.run_shell("sudo -iu postgres initdb -D /var/lib/postgres/data")?;
    } else {
        ctx.log("PostgreSQL data directory already initialized.");
    }

    ctx.run_shell("sudo systemctl enable --now postgresql")?;

    let exists = ctx.run_shell_capture(
        r#"cd /tmp && sudo -iu postgres psql -tAc "SELECT 1 FROM pg_roles WHERE rolname='postgres'""#,
    )?;

    if exists == "1" {
        ctx.run_shell(
            r#"cd /tmp && sudo -iu postgres psql -c "ALTER USER postgres WITH PASSWORD 'postgres' CREATEDB;""#,
        )?;
    } else {
        ctx.run_shell(
            r#"cd /tmp && sudo -iu postgres psql -c "CREATE USER postgres WITH PASSWORD 'postgres' SUPERUSER CREATEDB;""#,
        )?;
    }

    ctx.log("PostgreSQL installed and configured.");
    Ok(())
}
