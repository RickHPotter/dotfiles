use crate::runner::ContextConfig;
use crate::tasks::TaskId;
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph, Wrap},
};
use std::io;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskStatus {
    Pending,
    Running,
    Done,
    Failed,
}

impl TaskStatus {
    fn badge(&self) -> (&'static str, Color) {
        match self {
            TaskStatus::Pending => ("PENDING", Color::DarkGray),
            TaskStatus::Running => ("RUNNING", Color::Yellow),
            TaskStatus::Done => (" DONE  ", Color::Green),
            TaskStatus::Failed => ("FAILED ", Color::Red),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusPane {
    Tasks,
    Logs,
}

struct TaskEntry {
    id: TaskId,
    selected: bool,
    status: TaskStatus,
}

enum WorkerMsg {
    Log(String),
    TaskStarted(usize),
    TaskFinished(usize, Result<(), String>),
    AllFinished,
}

struct App {
    tasks: Vec<TaskEntry>,
    list_state: ListState,
    logs: Vec<String>,
    log_scroll: u16,
    auto_scroll: bool,
    focus: FocusPane,
    running: bool,
    dry_run: bool,
    total_to_run: usize,
    completed_count: usize,
}

impl App {
    fn new(dry_run: bool) -> Self {
        let tasks = TaskId::visible()
            .iter()
            .map(|&id| TaskEntry {
                id,
                selected: true,
                status: TaskStatus::Pending,
            })
            .collect();
        let mut list_state = ListState::default();
        list_state.select(Some(0));

        Self {
            tasks,
            list_state,
            logs: vec![
                "Welcome to Omarchy Dotfiles TUI.".to_string(),
                "Use Space to toggle tasks, Enter/r to run selected, Tab to switch pane, q to quit."
                    .to_string(),
            ],
            log_scroll: 0,
            auto_scroll: true,
            focus: FocusPane::Tasks,
            running: false,
            dry_run,
            total_to_run: 0,
            completed_count: 0,
        }
    }

    fn selected_idx(&self) -> usize {
        self.list_state.selected().unwrap_or(0)
    }

    fn move_selection(&mut self, delta: isize) {
        if self.tasks.is_empty() {
            return;
        }
        let len = self.tasks.len() as isize;
        let next = (self.selected_idx() as isize + delta).clamp(0, len - 1) as usize;
        self.list_state.select(Some(next));
    }

    fn toggle_current(&mut self) {
        if self.running {
            return;
        }
        let idx = self.selected_idx();
        if let Some(entry) = self.tasks.get_mut(idx) {
            entry.selected = !entry.selected;
        }
    }

    fn set_all(&mut self, val: bool) {
        if self.running {
            return;
        }
        for t in &mut self.tasks {
            t.selected = val;
        }
    }

    fn push_log(&mut self, line: String) {
        self.logs.push(line);
        if self.logs.len() > 2000 {
            let drain = self.logs.len() - 2000;
            self.logs.drain(0..drain);
        }
    }
}

pub fn run_tui(dry_run: bool) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = event_loop(&mut terminal, dry_run);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

fn suspend_tui<B: ratatui::backend::Backend + io::Write>(
    terminal: &mut Terminal<B>,
) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn resume_tui<B: ratatui::backend::Backend + io::Write>(
    terminal: &mut Terminal<B>,
) -> Result<()> {
    enable_raw_mode()?;
    execute!(terminal.backend_mut(), EnterAlternateScreen)?;
    terminal.clear()?;
    Ok(())
}

fn event_loop(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, dry_run: bool) -> Result<()> {
    let mut app = App::new(dry_run);
    let mut rx: Option<Receiver<WorkerMsg>> = None;

    loop {
        if let Some(receiver) = &rx {
            while let Ok(msg) = receiver.try_recv() {
                match msg {
                    WorkerMsg::Log(line) => app.push_log(line),
                    WorkerMsg::TaskStarted(idx) => {
                        if let Some(t) = app.tasks.get_mut(idx) {
                            t.status = TaskStatus::Running;
                            let label = t.id.label();
                            app.push_log(format!("==> Starting: {label}"));
                        }
                    }
                    WorkerMsg::TaskFinished(idx, result) => {
                        app.completed_count += 1;
                        if let Some(t) = app.tasks.get_mut(idx) {
                            let label = t.id.label();
                            match result {
                                Ok(()) => {
                                    t.status = TaskStatus::Done;
                                    app.push_log(format!("✓ Completed: {label}"));
                                }
                                Err(err) => {
                                    t.status = TaskStatus::Failed;
                                    app.push_log(format!("✗ Failed {label}: {err}"));
                                }
                            }
                        }
                    }
                    WorkerMsg::AllFinished => {
                        app.running = false;
                        app.push_log("=== All selected tasks finished ===".to_string());
                    }
                }
            }
        }

        if !app.running {
            rx = None;
        }

        terminal.draw(|f| draw_ui(f, &mut app))?;

        if event::poll(Duration::from_millis(80))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc if !app.running => break,
                KeyCode::Tab => {
                    app.focus = match app.focus {
                        FocusPane::Tasks => FocusPane::Logs,
                        FocusPane::Logs => FocusPane::Tasks,
                    };
                }
                KeyCode::Up | KeyCode::Char('k') => match app.focus {
                    FocusPane::Tasks => app.move_selection(-1),
                    FocusPane::Logs => {
                        app.auto_scroll = false;
                        app.log_scroll = app.log_scroll.saturating_sub(1);
                    }
                },
                KeyCode::Down | KeyCode::Char('j') => match app.focus {
                    FocusPane::Tasks => app.move_selection(1),
                    FocusPane::Logs => {
                        app.auto_scroll = false;
                        app.log_scroll = app.log_scroll.saturating_add(1);
                    }
                },
                KeyCode::PageUp => {
                    app.auto_scroll = false;
                    app.log_scroll = app.log_scroll.saturating_sub(10);
                }
                KeyCode::PageDown => {
                    app.auto_scroll = false;
                    app.log_scroll = app.log_scroll.saturating_add(10);
                }
                KeyCode::Char(' ') => app.toggle_current(),
                KeyCode::Char('a') => app.set_all(true),
                KeyCode::Char('n') => app.set_all(false),
                KeyCode::Enter | KeyCode::Char('r') if !app.running => {
                    let selected_indices: Vec<(usize, TaskId)> = app
                        .tasks
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.selected)
                        .map(|(i, t)| (i, t.id))
                        .collect();

                    if selected_indices.is_empty() {
                        app.push_log("No tasks selected.".to_string());
                        continue;
                    }

                    // Pre-authenticate sudo if needed, and run any interactive tasks cleanly outside raw mode.
                    let needs_sudo = selected_indices.iter().any(|(_, id)| id.needs_sudo());
                    let interactive_tasks: Vec<(usize, TaskId)> = selected_indices
                        .iter()
                        .copied()
                        .filter(|(_, id)| id.is_interactive())
                        .collect();
                    let bg_tasks: Vec<(usize, TaskId)> = selected_indices
                        .iter()
                        .copied()
                        .filter(|(_, id)| !id.is_interactive())
                        .collect();

                    for (idx, _) in &selected_indices {
                        app.tasks[*idx].status = TaskStatus::Pending;
                    }
                    app.total_to_run = selected_indices.len();
                    app.completed_count = 0;
                    app.auto_scroll = true;

                    if !dry_run && (needs_sudo || !interactive_tasks.is_empty()) {
                        suspend_tui(terminal)?;
                        if needs_sudo {
                            println!("Authenticating sudo for privileged tasks...");
                            let _ = Command::new("sudo").arg("-v").status();
                        }
                        if !interactive_tasks.is_empty()
                            && let Ok(ctx) = ContextConfig::new(dry_run, None)
                        {
                            for (idx, id) in &interactive_tasks {
                                app.tasks[*idx].status = TaskStatus::Running;
                                match id.run(&ctx) {
                                    Ok(()) => app.tasks[*idx].status = TaskStatus::Done,
                                    Err(e) => {
                                        app.tasks[*idx].status = TaskStatus::Failed;
                                        app.push_log(format!("✗ Failed {}: {e}", id.label()));
                                    }
                                }
                                app.completed_count += 1;
                            }
                        }
                        resume_tui(terminal)?;
                    } else if dry_run {
                        for (idx, id) in &interactive_tasks {
                            app.tasks[*idx].status = TaskStatus::Done;
                            app.completed_count += 1;
                            app.push_log(format!("[dry-run] Would run interactive task: {}", id.label()));
                        }
                    }

                    if !bg_tasks.is_empty() {
                        app.running = true;
                        let (tx, new_rx) = mpsc::channel();
                        rx = Some(new_rx);
                        std::thread::spawn(move || {
                            let (log_tx, log_rx) = mpsc::channel::<String>();
                            let tx_fwd = tx.clone();
                            let fwd_handle = std::thread::spawn(move || {
                                for line in log_rx {
                                    let _ = tx_fwd.send(WorkerMsg::Log(line));
                                }
                            });

                            let ctx = match ContextConfig::new(dry_run, Some(log_tx)) {
                                Ok(c) => c,
                                Err(e) => {
                                    let _ = tx.send(WorkerMsg::Log(format!("Init error: {e}")));
                                    let _ = tx.send(WorkerMsg::AllFinished);
                                    return;
                                }
                            };

                            for (idx, id) in bg_tasks {
                                let _ = tx.send(WorkerMsg::TaskStarted(idx));
                                let res = id.run(&ctx).map_err(|e| e.to_string());
                                let _ = tx.send(WorkerMsg::TaskFinished(idx, res));
                            }

                            drop(ctx);
                            let _ = fwd_handle.join();
                            let _ = tx.send(WorkerMsg::AllFinished);
                        });
                    } else {
                        app.push_log("=== Selected tasks finished ===".to_string());
                    }
                }
                _ => {}
            }
        }
    }

    Ok(())
}

fn draw_ui(f: &mut ratatui::Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(12),
            Constraint::Length(12),
            Constraint::Length(3),
        ])
        .split(f.area());

    let mode_tag = if app.dry_run { " [DRY-RUN]" } else { "" };
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" Omarchy Dotfiles{mode_tag} "),
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | Space: toggle | a/n: all/none | Enter/r: run | Tab: pane | q: quit"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, chunks[0]);

    let tasks_border = if app.focus == FocusPane::Tasks {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .map(|entry| {
            let check = if entry.selected { "[x]" } else { "[ ]" };
            let (badge, color) = entry.status.badge();
            ListItem::new(Line::from(vec![
                Span::raw(format!("{check} ")),
                Span::styled(format!("[{badge}] "), Style::default().fg(color)),
                Span::styled(entry.id.label(), Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" — {}", entry.id.description()),
                    Style::default().fg(Color::Gray),
                ),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Tasks ")
                .borders(Borders::ALL)
                .border_style(tasks_border),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );
    f.render_stateful_widget(list, chunks[1], &mut app.list_state);

    let logs_border = if app.focus == FocusPane::Logs {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let log_lines: Vec<Line> = app.logs.iter().map(|l| Line::from(l.as_str())).collect();
    let visible_height = chunks[2].height.saturating_sub(2);
    let max_scroll = (log_lines.len() as u16).saturating_sub(visible_height);
    if app.auto_scroll {
        app.log_scroll = max_scroll;
    } else {
        app.log_scroll = app.log_scroll.min(max_scroll);
    }

    let logs_widget = Paragraph::new(log_lines)
        .wrap(Wrap { trim: false })
        .scroll((app.log_scroll, 0))
        .block(
            Block::default()
                .title(" Output ")
                .borders(Borders::ALL)
                .border_style(logs_border),
        );
    f.render_widget(logs_widget, chunks[2]);

    let ratio = if app.total_to_run == 0 {
        0.0
    } else {
        (app.completed_count as f64 / app.total_to_run as f64).clamp(0.0, 1.0)
    };
    let status_label = if app.running {
        format!("Running ({}/{})", app.completed_count, app.total_to_run)
    } else if app.total_to_run > 0 {
        format!("Finished ({}/{})", app.completed_count, app.total_to_run)
    } else {
        "Ready".to_string()
    };
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Green))
        .ratio(ratio)
        .label(status_label);
    f.render_widget(gauge, chunks[3]);
}
