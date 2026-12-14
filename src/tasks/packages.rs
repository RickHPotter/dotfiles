use crate::runner::ContextConfig;
use anyhow::Result;

const ARCH_PACKAGES: &[&str] = &[
    "base-devel",
    "autoconf",
    "automake",
    "bat",
    "bison",
    "cmake",
    "curl",
    "eza",
    "fzf",
    "git",
    "gnupg",
    "graphviz",
    "imagemagick",
    "lazygit",
    "libffi",
    "libxslt",
    "libyaml",
    "lldb",
    "make",
    "openssl",
    "patch",
    "postgresql-libs",
    "redis",
    "ripgrep",
    "sqlite",
    "tmux",
    "unzip",
    "wget",
    "wl-clipboard",
    "xclip",
    "xdg-utils",
    "zlib",
];

pub fn run(ctx: &ContextConfig) -> Result<()> {
    ctx.log("Installing Arch/Omarchy base packages via pacman...");
    let pkg_list = ARCH_PACKAGES.join(" ");
    ctx.run_shell(&format!("sudo pacman -S --needed --noconfirm {pkg_list}"))?;
    ctx.log("Base packages installed.");
    Ok(())
}
