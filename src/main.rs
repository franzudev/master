//! `master` — skill manager TUI.

mod app;
mod cli;
mod i18n;
mod skills;
mod ui;

use std::io::{self, Stdout};
use std::process::Command;
use std::time::Duration;

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::crossterm::{cursor::Hide, cursor::Show};
use ratatui::layout::Rect;

use crate::app::App;

type Backend = CrosstermBackend<Stdout>;

fn main() -> io::Result<()> {
    i18n::set_lang(i18n::detect());
    install_panic_hook();
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    terminal.hide_cursor()?;
    clear_viewport(&mut terminal)?;

    let mut app = App::new();
    let result = run(&mut terminal, &mut app);

    restore(&mut terminal)?;
    result
}

fn run(terminal: &mut Terminal<Backend>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| ui::draw(frame, app))?;

        if event::poll(Duration::from_millis(150))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.on_key(key);
        }
        app.tick();

        if app.should_quit {
            return Ok(());
        }
        if let Some(skill_dir) = app.pending_edit.take() {
            edit_skill(terminal, &skill_dir)?;
            app.refresh();
        }
    }
}

/// Leave the alternate screen and hand the terminal to the editor.
fn edit_skill(terminal: &mut Terminal<Backend>, skill_dir: &std::path::Path) -> io::Result<()> {
    let file = skill_dir.join("SKILL.md");
    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "vi".to_string());

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;
    terminal.show_cursor()?;

    let status = editor_status(&editor, &file);
    if let Err(err) = status {
        eprintln!("Impossibile avviare l'editor: {err}");
    }

    execute!(terminal.backend_mut(), EnterAlternateScreen, Hide)?;
    enable_raw_mode()?;
    clear_viewport(terminal)?;
    Ok(())
}

#[cfg(unix)]
fn editor_status(editor: &str, file: &std::path::Path) -> io::Result<std::process::ExitStatus> {
    Command::new("sh")
        .arg("-c")
        .arg(format!(
            "{editor} {}",
            shell_quote(&file.display().to_string())
        ))
        .status()
}

#[cfg(windows)]
fn editor_status(editor: &str, file: &std::path::Path) -> io::Result<std::process::ExitStatus> {
    Command::new("cmd")
        .arg("/C")
        .arg(format!("{editor} \"{}\"", file.display()))
        .status()
}

#[cfg(unix)]
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn clear_viewport(terminal: &mut Terminal<Backend>) -> io::Result<()> {
    let size = terminal.size()?;
    terminal.resize(Rect::new(0, 0, size.width, size.height))
}

fn restore(terminal: &mut Terminal<Backend>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;
    terminal.show_cursor()?;
    Ok(())
}

fn install_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        hook(info);
    }));
}
