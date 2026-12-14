mod runner;
mod tasks;
mod tui;

use anyhow::Result;
use clap::Parser;
use runner::ContextConfig;
use tasks::TaskId;

#[derive(Parser, Debug)]
#[command(
    name = "dotfiles",
    version,
    about = "Omarchy dotfiles installer (CLI & TUI)"
)]
struct Cli {
    /// Launch interactive TUI (default when no task flags are provided)
    #[arg(long)]
    tui: bool,

    /// Run all tasks
    #[arg(long)]
    all: bool,

    /// Run all tasks except Neovim setup
    #[arg(long)]
    except_neovim: bool,

    /// Run only Neovim (HazyVim + LSPs) setup
    #[arg(long)]
    only_neovim: bool,

    /// List available tasks and exit
    #[arg(long)]
    list: bool,

    /// Print commands without executing them
    #[arg(long)]
    dry_run: bool,

    /// Run specific tasks individually
    #[arg(long)]
    packages: bool,
    #[arg(long)]
    mise: bool,
    #[arg(long)]
    nvm: bool,
    #[arg(long)]
    bash: bool,
    #[arg(long)]
    tmux: bool,
    #[arg(long)]
    fonts: bool,
    #[arg(long)]
    touchcursor: bool,
    #[arg(long)]
    postgres: bool,
    #[arg(long)]
    git: bool,
    #[arg(long)]
    nvim: bool,

    /// Exclude specific tasks when using --all or --except-neovim
    #[arg(long)]
    no_packages: bool,
    #[arg(long)]
    no_mise: bool,
    #[arg(long)]
    no_nvm: bool,
    #[arg(long)]
    no_bash: bool,
    #[arg(long)]
    no_tmux: bool,
    #[arg(long)]
    no_fonts: bool,
    #[arg(long)]
    no_touchcursor: bool,
    #[arg(long)]
    no_postgres: bool,
    #[arg(long)]
    no_git: bool,
}

impl Cli {
    fn has_explicit_tasks(&self) -> bool {
        self.all
            || self.except_neovim
            || self.only_neovim
            || self.packages
            || self.mise
            || self.nvm
            || self.bash
            || self.tmux
            || self.fonts
            || self.touchcursor
            || self.postgres
            || self.git
            || self.nvim
    }

    fn selected_tasks(&self) -> Vec<TaskId> {
        let mut selected: Vec<TaskId> = if self.all {
            TaskId::visible().to_vec()
        } else if self.except_neovim {
            TaskId::except_neovim().to_vec()
        } else if self.only_neovim {
            vec![TaskId::Nvim]
        } else {
            let mut v = Vec::new();
            if self.packages {
                v.push(TaskId::Packages);
            }
            if self.mise {
                v.push(TaskId::Mise);
            }
            if self.nvm {
                v.push(TaskId::Nvm);
            }
            if self.bash {
                v.push(TaskId::Bash);
            }
            if self.tmux {
                v.push(TaskId::Tmux);
            }
            if self.fonts {
                v.push(TaskId::Fonts);
            }
            if self.touchcursor {
                v.push(TaskId::Touchcursor);
            }
            if self.postgres {
                v.push(TaskId::Postgresql);
            }
            if self.git {
                v.push(TaskId::Git);
            }
            if self.nvim {
                v.push(TaskId::Nvim);
            }
            v
        };

        selected.retain(|id| match id {
            TaskId::Packages => !self.no_packages,
            TaskId::Mise => !self.no_mise,
            TaskId::Nvm => !self.no_nvm,
            TaskId::Bash => !self.no_bash,
            TaskId::Tmux => !self.no_tmux,
            TaskId::Fonts => !self.no_fonts,
            TaskId::Touchcursor => !self.no_touchcursor,
            TaskId::Postgresql => !self.no_postgres,
            TaskId::Git => !self.no_git,
            TaskId::Nvim => true,
        });

        selected
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.list {
        println!("Available tasks:");
        for id in TaskId::visible() {
            println!("  --{:<13} {} — {}", id.slug(), id.label(), id.description());
        }
        return Ok(());
    }

    if cli.tui || !cli.has_explicit_tasks() {
        return tui::run_tui(cli.dry_run);
    }

    let tasks = cli.selected_tasks();
    if tasks.is_empty() {
        println!("No tasks selected.");
        return Ok(());
    }

    let ctx = ContextConfig::new(cli.dry_run, None)?;
    for id in tasks {
        println!("\n==> Running: {}", id.label());
        id.run(&ctx)?;
    }

    println!("\nAll selected tasks completed successfully.");
    Ok(())
}
