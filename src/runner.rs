use anyhow::{Context, Result, bail};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

#[derive(Clone)]
pub struct ContextConfig {
    pub repo_dir: PathBuf,
    pub home_dir: PathBuf,
    pub dry_run: bool,
    pub log_tx: Option<Sender<String>>,
}

impl ContextConfig {
    pub fn new(dry_run: bool, log_tx: Option<Sender<String>>) -> Result<Self> {
        let repo_dir = std::env::current_dir().context("Failed to get current directory")?;
        let home = std::env::var("HOME").context("HOME environment variable is not set")?;
        Ok(Self {
            repo_dir,
            home_dir: PathBuf::from(home),
            dry_run,
            log_tx,
        })
    }

    pub fn config_files_dir(&self) -> PathBuf {
        self.repo_dir.join("config_files")
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.repo_dir.join("assets")
    }

    pub fn log(&self, msg: impl AsRef<str>) {
        let line = msg.as_ref();
        if let Some(tx) = &self.log_tx {
            let _ = tx.send(line.to_string());
        } else {
            println!("{line}");
        }
    }

    pub fn run_shell(&self, cmd: &str) -> Result<()> {
        self.log(format!("$ {cmd}"));
        if self.dry_run {
            return Ok(());
        }

        let mut child = Command::new("bash")
            .arg("-lc")
            .arg(cmd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("Failed to spawn: {cmd}"))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tx_out = self.log_tx.clone();
        let out_handle = std::thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if let Some(tx) = &tx_out {
                        let _ = tx.send(line);
                    } else {
                        println!("{line}");
                    }
                }
            }
        });

        let tx_err = self.log_tx.clone();
        let err_handle = std::thread::spawn(move || {
            let mut collected = Vec::new();
            if let Some(err) = stderr {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    collected.push(line.clone());
                    if let Some(tx) = &tx_err {
                        let _ = tx.send(format!("[stderr] {line}"));
                    } else {
                        eprintln!("{line}");
                    }
                }
            }
            collected
        });

        let status = child.wait().with_context(|| format!("Failed waiting on: {cmd}"))?;
        let _ = out_handle.join();
        let err_lines = err_handle.join().unwrap_or_default();

        if !status.success() {
            let tail = err_lines
                .into_iter()
                .rev()
                .take(5)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            bail!("Command failed ({}): {cmd}\n{tail}", status);
        }
        Ok(())
    }

    pub fn run_shell_capture(&self, cmd: &str) -> Result<String> {
        if self.dry_run {
            self.log(format!("$ {cmd} (dry-run capture)"));
            return Ok(String::new());
        }
        let output = Command::new("bash")
            .arg("-lc")
            .arg(cmd)
            .output()
            .with_context(|| format!("Failed to run: {cmd}"))?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            bail!("Command failed ({}): {cmd}\n{err}", output.status);
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    pub fn ensure_dir(&self, path: &Path) -> Result<()> {
        self.log(format!("mkdir -p {}", path.display()));
        if !self.dry_run {
            fs::create_dir_all(path)
                .with_context(|| format!("Failed to create directory {}", path.display()))?;
        }
        Ok(())
    }

    pub fn copy_file(&self, src: &Path, dst: &Path) -> Result<()> {
        self.log(format!("cp {} -> {}", src.display(), dst.display()));
        if !self.dry_run {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(src, dst).with_context(|| {
                format!("Failed to copy {} to {}", src.display(), dst.display())
            })?;
        }
        Ok(())
    }

    pub fn git_clone_fresh(&self, repo: &str, dest: &Path) -> Result<()> {
        if dest.exists() {
            self.log(format!("rm -rf {}", dest.display()));
            if !self.dry_run {
                fs::remove_dir_all(dest)
                    .with_context(|| format!("Failed to remove {}", dest.display()))?;
            }
        }
        if let Some(parent) = dest.parent() {
            self.ensure_dir(parent)?;
        }
        let url = format!("https://github.com/{repo}.git");
        self.run_shell(&format!("git clone --quiet \"{url}\" \"{}\"", dest.display()))
    }

    pub fn upsert_managed_block(
        &self,
        target: &Path,
        start_marker: &str,
        end_marker: &str,
        block_body: &str,
    ) -> Result<()> {
        self.log(format!("Updating managed block in {}", target.display()));
        if self.dry_run {
            return Ok(());
        }

        let existing = if target.exists() {
            fs::read_to_string(target)
                .with_context(|| format!("Failed to read {}", target.display()))?
        } else {
            String::new()
        };

        let managed = format!("{start_marker}\n{block_body}\n{end_marker}");
        let updated = if let (Some(start_idx), Some(end_idx)) =
            (existing.find(start_marker), existing.find(end_marker))
        {
            if end_idx >= start_idx {
                let after_end = end_idx + end_marker.len();
                let before = existing[..start_idx].trim_end_matches('\n');
                let after = existing[after_end..].trim_start_matches('\n');
                match (before.is_empty(), after.is_empty()) {
                    (true, true) => format!("{managed}\n"),
                    (true, false) => format!("{managed}\n\n{after}"),
                    (false, true) => format!("{before}\n\n{managed}\n"),
                    (false, false) => format!("{before}\n\n{managed}\n\n{after}"),
                }
            } else {
                format!("{}\n\n{managed}\n", existing.trim_end_matches('\n'))
            }
        } else if existing.trim().is_empty() {
            format!("{managed}\n")
        } else {
            format!("{}\n\n{managed}\n", existing.trim_end_matches('\n'))
        };

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, updated)
            .with_context(|| format!("Failed to write {}", target.display()))?;
        Ok(())
    }
}
