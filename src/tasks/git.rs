use crate::runner::ContextConfig;
use anyhow::Result;
use std::io::{self, Write};

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Setting up Git & SSH key...");

    let ssh_dir = ctx.home_dir.join(".ssh");
    let key_path = ssh_dir.join("id_ed25519");
    let pub_path = ssh_dir.join("id_ed25519.pub");
    ctx.ensure_dir(&ssh_dir)?;

    if !key_path.exists() {
        ctx.run_shell(&format!(
            "ssh-keygen -t ed25519 -N '' -f \"{}\"",
            key_path.display()
        ))?;
    } else {
        ctx.log("SSH key ~/.ssh/id_ed25519 already exists, skipping keygen.");
    }

    if !ctx.dry_run && pub_path.exists() {
        let pub_key = std::fs::read_to_string(&pub_path)?;
        println!("\nYour SSH public key (add at https://github.com/settings/ssh/new):\n{pub_key}");
    }

    if ctx.dry_run {
        ctx.log("Dry-run: would prompt for git user.name and user.email.");
        return Ok(());
    }

    let existing_name = ctx
        .run_shell_capture("git config --global user.name || true")
        .unwrap_or_default();
    let existing_email = ctx
        .run_shell_capture("git config --global user.email || true")
        .unwrap_or_default();

    let name = prompt_with_default("GitHub user.name", &existing_name)?;
    if !name.is_empty() {
        ctx.run_shell(&format!("git config --global user.name \"{}\"", escape_dq(&name)))?;
    }

    let email = prompt_with_default("GitHub user.email", &existing_email)?;
    if !email.is_empty() {
        ctx.run_shell(&format!("git config --global user.email \"{}\"", escape_dq(&email)))?;
    }

    ctx.log("Git configured.");
    Ok(())
}

fn prompt_with_default(label: &str, current: &str) -> Result<String> {
    if current.is_empty() {
        print!("{label}: ");
    } else {
        print!("{label} [{current}]: ");
    }
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        Ok(current.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn escape_dq(s: &str) -> String {
    s.replace('"', "\\\"")
}
