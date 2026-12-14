pub mod bash;
pub mod fonts;
pub mod git;
pub mod mise;
pub mod nvim;
pub mod nvm;
pub mod packages;
pub mod postgresql;
pub mod tmux;
pub mod touchcursor;

use crate::runner::ContextConfig;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskId {
    Packages,
    Mise,
    Nvm,
    Bash,
    Tmux,
    Fonts,
    Touchcursor,
    Postgresql,
    Git,
    Nvim,
}

impl TaskId {
    pub fn visible() -> &'static [TaskId] {
        &[
            TaskId::Packages,
            TaskId::Mise,
            TaskId::Nvm,
            TaskId::Bash,
            TaskId::Tmux,
            TaskId::Fonts,
            TaskId::Touchcursor,
            TaskId::Postgresql,
            TaskId::Nvim,
        ]
    }

    pub fn except_neovim() -> &'static [TaskId] {
        &[
            TaskId::Packages,
            TaskId::Mise,
            TaskId::Nvm,
            TaskId::Bash,
            TaskId::Tmux,
            TaskId::Fonts,
            TaskId::Touchcursor,
            TaskId::Postgresql,
        ]
    }

    pub fn slug(&self) -> &'static str {
        match self {
            TaskId::Packages => "packages",
            TaskId::Mise => "mise",
            TaskId::Nvm => "nvm",
            TaskId::Bash => "bash",
            TaskId::Tmux => "tmux",
            TaskId::Fonts => "fonts",
            TaskId::Touchcursor => "touchcursor",
            TaskId::Postgresql => "postgres",
            TaskId::Git => "git",
            TaskId::Nvim => "nvim",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            TaskId::Packages => "System Packages (pacman)",
            TaskId::Mise => "Mise Languages (Ruby, Go, Rust)",
            TaskId::Nvm => "NVM & Node.js",
            TaskId::Bash => "Bash Aliases & Paths",
            TaskId::Tmux => "Tmux & TPM Plugins",
            TaskId::Fonts => "Nerd Fonts",
            TaskId::Touchcursor => "Touchcursor",
            TaskId::Postgresql => "PostgreSQL",
            TaskId::Git => "Git & SSH Key",
            TaskId::Nvim => "Neovim (HazyVim + LSPs)",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TaskId::Packages => "Install Arch build deps, CLI tools, and libraries via pacman",
            TaskId::Mise => "Install and activate global Ruby, Go, and Rust via mise",
            TaskId::Nvm => "Install nvm and latest Node.js",
            TaskId::Bash => "Install custom aliases/paths and source them in ~/.bashrc",
            TaskId::Tmux => "Install TPM and copy .tmux.conf / .tmux.reset.conf",
            TaskId::Fonts => "Install fonts from assets/fonts into ~/.local/share/fonts",
            TaskId::Touchcursor => "Build touchcursor-linux and enable systemd user service",
            TaskId::Postgresql => "Install PostgreSQL, initdb, and configure postgres role",
            TaskId::Git => "Generate SSH key (if missing) and set global git user/email",
            TaskId::Nvim => "Clone HazyVim and install Ruby/Node/Go/Rust LSP tooling",
        }
    }

    pub fn needs_sudo(&self) -> bool {
        matches!(
            self,
            TaskId::Packages | TaskId::Touchcursor | TaskId::Postgresql | TaskId::Nvim
        )
    }

    pub fn is_interactive(&self) -> bool {
        matches!(self, TaskId::Git)
    }

    pub fn run(&self, ctx: &ContextConfig) -> Result<()> {
        match self {
            TaskId::Packages => packages::run(ctx),
            TaskId::Mise => mise::run(ctx),
            TaskId::Nvm => nvm::run(ctx),
            TaskId::Bash => bash::run(ctx),
            TaskId::Tmux => tmux::run(ctx),
            TaskId::Fonts => fonts::run(ctx),
            TaskId::Touchcursor => touchcursor::run(ctx),
            TaskId::Postgresql => postgresql::run(ctx),
            TaskId::Git => git::run(ctx),
            TaskId::Nvim => nvim::run(ctx),
        }
    }
}
