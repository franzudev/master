//! Application state, key handling and actions.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::SystemTime;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use crate::cli::{self, CliKind, CliMsg};
use crate::i18n::s as tr;
use crate::skills::{self, Agents, Skill};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Local,
    Remote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Filter,
    Table,
    Search,
    Results,
}

#[derive(Clone, Copy, Debug)]
pub enum Modal {
    Delete { skill: usize },
    Copy { skill: usize, target: usize },
    Origin { cursor: usize },
}

#[derive(Clone, Debug, Default)]
pub struct TextInput {
    chars: Vec<char>,
    cursor: usize,
}

impl TextInput {
    pub fn value(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn insert(&mut self, c: char) {
        self.chars.insert(self.cursor, c);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.chars.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.chars.len();
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }
}

pub struct App {
    pub tab: Tab,
    pub focus: Focus,
    pub all_skills: Vec<Skill>,
    pub filtered: Vec<usize>,
    pub agents: Agents,
    pub filter: TextInput,
    pub origin: Option<String>,
    pub search: TextInput,
    pub local_state: TableState,
    pub results: Vec<skills::FindResult>,
    pub results_state: TableState,
    pub copy_state: TableState,
    pub log: Vec<String>,
    pub modal: Option<Modal>,
    pub status: Option<(String, bool)>,
    pub cli_running: bool,
    pub should_quit: bool,
    pub pending_edit: Option<PathBuf>,
    status_ticks: u8,
    cli: Option<Receiver<CliMsg>>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> App {
        let all_skills = skills::scan_roots();
        let agents = Agents::load();
        let mut app = App {
            tab: Tab::Local,
            focus: Focus::Table,
            all_skills,
            filtered: Vec::new(),
            agents,
            filter: TextInput::default(),
            origin: None,
            search: TextInput::default(),
            local_state: TableState::default(),
            results: Vec::new(),
            results_state: TableState::default(),
            copy_state: TableState::default(),
            log: vec![tr().log_ready.to_string()],
            modal: None,
            status: None,
            cli_running: false,
            should_quit: false,
            pending_edit: None,
            status_ticks: 0,
            cli: None,
        };
        app.apply_filter();
        app
    }

    #[cfg(test)]
    pub fn demo(all_skills: Vec<Skill>, agents: Agents) -> App {
        crate::i18n::set_lang(crate::i18n::Lang::It);
        let mut app = App {
            all_skills,
            agents,
            ..App::default_for_test()
        };
        app.apply_filter();
        app
    }

    #[cfg(test)]
    fn default_for_test() -> App {
        crate::i18n::set_lang(crate::i18n::Lang::It);
        App {
            tab: Tab::Local,
            focus: Focus::Table,
            all_skills: Vec::new(),
            filtered: Vec::new(),
            agents: Agents::default(),
            filter: TextInput::default(),
            origin: None,
            search: TextInput::default(),
            local_state: TableState::default(),
            results: Vec::new(),
            results_state: TableState::default(),
            copy_state: TableState::default(),
            log: Vec::new(),
            modal: None,
            status: None,
            cli_running: false,
            should_quit: false,
            pending_edit: None,
            status_ticks: 0,
            cli: None,
        }
    }

    pub fn refresh(&mut self) {
        self.all_skills = skills::scan_roots();
        self.agents = Agents::load();
        self.apply_filter();
    }

    pub fn apply_filter(&mut self) {
        let q = self.filter.value().to_lowercase();
        let origin = self.origin.clone();
        self.filtered = self
            .all_skills
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                origin.as_ref().is_none_or(|id| &s.root == id)
                    && (q.is_empty()
                        || s.name.to_lowercase().contains(&q)
                        || s.description.to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect();
        self.local_state.select(if self.filtered.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    pub fn selected_skill(&self) -> Option<&Skill> {
        self.filtered
            .get(self.local_state.selected()?)
            .and_then(|i| self.all_skills.get(*i))
    }

    fn selected_all_index(&self) -> Option<usize> {
        self.local_state
            .selected()
            .and_then(|i| self.filtered.get(i))
            .copied()
    }

    fn set_status(&mut self, message: impl Into<String>, error: bool) {
        self.status = Some((message.into(), error));
        self.status_ticks = 0;
    }

    pub fn switch_tab(&mut self) {
        match self.tab {
            Tab::Local => {
                self.tab = Tab::Remote;
                self.focus = if self.results.is_empty() {
                    Focus::Search
                } else {
                    Focus::Results
                };
            }
            Tab::Remote => {
                self.tab = Tab::Local;
                self.focus = Focus::Table;
            }
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c')) {
            self.should_quit = true;
            return;
        }
        if let Some(modal) = self.modal {
            self.modal_key(modal, key);
            return;
        }
        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            self.switch_tab();
            return;
        }
        match self.focus {
            Focus::Filter | Focus::Search => self.input_key(key),
            Focus::Table | Focus::Results => self.table_key(key),
        }
    }

    fn input_key(&mut self, key: KeyEvent) {
        let is_filter = self.focus == Focus::Filter;
        match key.code {
            KeyCode::Esc => {
                self.focus = if is_filter {
                    Focus::Table
                } else {
                    Focus::Results
                };
            }
            KeyCode::Enter => {
                if is_filter {
                    self.focus = Focus::Table;
                } else {
                    self.do_find();
                }
            }
            KeyCode::Backspace => {
                if is_filter {
                    self.filter.backspace();
                    self.apply_filter();
                } else {
                    self.search.backspace();
                }
            }
            KeyCode::Delete => {
                if is_filter {
                    self.filter.delete();
                    self.apply_filter();
                } else {
                    self.search.delete();
                }
            }
            KeyCode::Left => {
                if is_filter {
                    self.filter.left();
                } else {
                    self.search.left();
                }
            }
            KeyCode::Right => {
                if is_filter {
                    self.filter.right();
                } else {
                    self.search.right();
                }
            }
            KeyCode::Home => {
                if is_filter {
                    self.filter.home();
                } else {
                    self.search.home();
                }
            }
            KeyCode::End => {
                if is_filter {
                    self.filter.end();
                } else {
                    self.search.end();
                }
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if is_filter {
                    self.filter.insert(c);
                    self.apply_filter();
                } else {
                    self.search.insert(c);
                }
            }
            _ => {}
        }
    }

    fn table_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::PageUp => self.move_selection(-8),
            KeyCode::PageDown => self.move_selection(8),
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('r') => {
                self.refresh();
                self.set_status(tr().st_reloaded, false);
            }
            KeyCode::Char('/') => {
                self.tab = Tab::Local;
                self.focus = Focus::Filter;
            }
            KeyCode::Char('f') => {
                self.tab = Tab::Remote;
                self.focus = Focus::Search;
            }
            KeyCode::Char('d') if self.tab == Tab::Local => self.open_delete(),
            KeyCode::Char('c') if self.tab == Tab::Local => self.open_copy(),
            KeyCode::Char('s') if self.tab == Tab::Local => self.open_origin(),
            KeyCode::Char('e') if self.tab == Tab::Local => self.open_edit(),
            KeyCode::Char('u') if self.tab == Tab::Local => self.update_selected(),
            KeyCode::Char('i') if self.tab == Tab::Remote => self.install_selected(),
            KeyCode::Char('o') if self.tab == Tab::Remote => self.open_selected(),
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.tab == Tab::Local {
            move_in(&mut self.local_state, self.filtered.len(), delta);
        } else {
            move_in(&mut self.results_state, self.results.len(), delta);
        }
    }

    fn modal_key(&mut self, modal: Modal, key: KeyEvent) {
        match modal {
            Modal::Delete { .. } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => self.confirm_delete(),
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => self.modal = None,
                _ => {}
            },
            Modal::Origin { cursor } => match key.code {
                KeyCode::Esc => self.modal = None,
                KeyCode::Enter => self.apply_origin(cursor),
                KeyCode::Up | KeyCode::Char('k') => {
                    self.modal = Some(Modal::Origin {
                        cursor: cursor.saturating_sub(1),
                    });
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let len = self.origin_options().len();
                    self.modal = Some(Modal::Origin {
                        cursor: (cursor + 1).min(len.saturating_sub(1)),
                    });
                }
                _ => {}
            },
            Modal::Copy { skill, target } => match key.code {
                KeyCode::Esc => self.modal = None,
                KeyCode::Enter => self.confirm_copy(),
                KeyCode::Up | KeyCode::Char('k') => {
                    self.modal = Some(Modal::Copy {
                        skill,
                        target: target.saturating_sub(1),
                    });
                    self.copy_state.select(Some(target.saturating_sub(1)));
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let len = self
                        .all_skills
                        .get(skill)
                        .map(|s| self.copy_targets(&s.root).len())
                        .unwrap_or(0);
                    let next = (target + 1).min(len.saturating_sub(1));
                    self.modal = Some(Modal::Copy {
                        skill,
                        target: next,
                    });
                    self.copy_state.select(Some(next));
                }
                _ => {}
            },
        }
    }

    pub fn open_delete(&mut self) {
        if let Some(skill) = self.selected_all_index() {
            self.modal = Some(Modal::Delete { skill });
        }
    }

    pub fn origin_options(&self) -> Vec<(Option<String>, String, usize)> {
        let mut out = vec![(None, tr().all_origins.to_string(), self.all_skills.len())];
        for id in skills::ROOT_IDS {
            let count = self.all_skills.iter().filter(|s| s.root == id).count();
            if count > 0 {
                out.push((
                    Some(id.to_string()),
                    skills::root_label(id).to_string(),
                    count,
                ));
            }
        }
        out
    }

    pub fn open_origin(&mut self) {
        let current = self.origin.clone();
        let cursor = self
            .origin_options()
            .iter()
            .position(|(id, _, _)| id.as_deref() == current.as_deref())
            .unwrap_or(0);
        self.modal = Some(Modal::Origin { cursor });
    }

    fn apply_origin(&mut self, cursor: usize) {
        let options = self.origin_options();
        let Some((id, label, _)) = options.get(cursor).cloned() else {
            self.modal = None;
            return;
        };
        self.origin = id;
        self.modal = None;
        self.apply_filter();
        let message = match label.as_str() {
            l if l == tr().all_origins => format!("{}: {}", tr().k_origin, tr().all_word),
            other => format!("{}: {other}", tr().k_origin),
        };
        self.set_status(message, false);
    }

    pub fn open_copy(&mut self) {
        let Some(skill) = self.selected_all_index() else {
            return;
        };
        self.copy_state.select(Some(0));
        self.modal = Some(Modal::Copy { skill, target: 0 });
    }

    fn open_edit(&mut self) {
        let Some(skill) = self.selected_skill().cloned() else {
            return;
        };
        self.pending_edit = Some(skill.path);
    }

    fn confirm_delete(&mut self) {
        let Some(Modal::Delete { skill }) = self.modal else {
            return;
        };
        self.modal = None;
        let Some(entry) = self.all_skills.get(skill) else {
            return;
        };
        let (name, path) = (entry.name.clone(), entry.path.clone());
        let result = if path.is_symlink() {
            std::fs::remove_file(&path)
        } else {
            std::fs::remove_dir_all(&path)
        };
        match result {
            Ok(()) => self.set_status(format!("{}: {name}", tr().st_deleted), false),
            Err(err) => self.set_status(format!("{}: {err}", tr().st_error), true),
        }
        self.refresh();
    }

    fn confirm_copy(&mut self) {
        let Some(Modal::Copy { skill, target }) = self.modal else {
            return;
        };
        self.modal = None;
        let Some(entry) = self.all_skills.get(skill) else {
            return;
        };
        let (name, source) = (entry.name.clone(), entry.path.clone());
        let targets = self.copy_targets(&entry.root);
        let Some((_, dest)) = targets.get(target) else {
            return;
        };
        let Some(dir_name) = source.file_name() else {
            return;
        };
        let destination = dest.join(dir_name);
        let result = if source.is_symlink() {
            let origin = source.canonicalize().unwrap_or_else(|_| source.clone());
            make_symlink(&origin, &destination)
        } else {
            copy_tree(&source, &destination)
        };
        match result {
            Ok(()) => self.set_status(
                format!(
                    "{} '{name}' {} {}",
                    tr().st_copied,
                    tr().m_copy_to,
                    destination.display()
                ),
                false,
            ),
            Err(err) => self.set_status(format!("{}: {err}", tr().st_error), true),
        }
        self.refresh();
    }

    pub fn copy_targets(&self, current_root: &str) -> Vec<(String, PathBuf)> {
        skills::ROOT_IDS
            .iter()
            .filter(|id| **id != current_root)
            .filter_map(|id| {
                skills::root_path(id).map(|path| (skills::root_label(id).to_string(), path))
            })
            .collect()
    }

    fn update_selected(&mut self) {
        let Some(skill) = self.selected_skill() else {
            return;
        };
        let cmd = vec![
            "npx".into(),
            "-y".into(),
            "skills".into(),
            "update".into(),
            skill.name.clone(),
            "-g".into(),
            "-y".into(),
        ];
        self.run_cli(cmd, CliKind::Refresh);
    }

    fn install_selected(&mut self) {
        let Some(row) = self
            .results_state
            .selected()
            .and_then(|i| self.results.get(i))
        else {
            return;
        };
        let cmd = vec![
            "npx".into(),
            "-y".into(),
            "skills".into(),
            "add".into(),
            row.pkg.clone(),
            "-g".into(),
        ];
        self.run_cli(cmd, CliKind::Refresh);
    }

    fn open_selected(&mut self) {
        let Some(row) = self
            .results_state
            .selected()
            .and_then(|i| self.results.get(i))
        else {
            return;
        };
        let url = if row.url.is_empty() {
            format!("https://skills.sh/{}", row.pkg.replace('@', "/"))
        } else {
            row.url.clone()
        };
        let result = open_url(&url);
        match result {
            Ok(()) => self.set_status(tr().st_opened_browser, false),
            Err(err) => self.set_status(format!("{}: {err}", tr().st_error), true),
        }
    }

    fn do_find(&mut self) {
        let query = self.search.value().trim().to_string();
        if query.is_empty() {
            return;
        }
        let cmd = vec![
            "npx".into(),
            "-y".into(),
            "skills".into(),
            "find".into(),
            query,
        ];
        self.run_cli(cmd, CliKind::Find);
    }

    fn run_cli(&mut self, cmd: Vec<String>, kind: CliKind) {
        self.tab = Tab::Remote;
        self.focus = match kind {
            CliKind::Find => Focus::Search,
            CliKind::Refresh => Focus::Results,
        };
        self.log.push(format!("$ {}", cmd.join(" ")));
        self.cli = Some(cli::spawn(cmd, kind));
        self.cli_running = true;
    }

    pub fn tick(&mut self) {
        let messages: Vec<CliMsg> = self
            .cli
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for message in messages {
            match message {
                CliMsg::Line(line) => {
                    self.log.push(line);
                    if self.log.len() > 500 {
                        self.log.drain(..100);
                    }
                }
                CliMsg::Done { ok, text, kind } => {
                    self.cli = None;
                    self.cli_running = false;
                    self.finish_cli(ok, &text, kind);
                }
            }
        }
        if self.status.is_some() {
            self.status_ticks = self.status_ticks.saturating_add(1);
            if self.status_ticks > 30 {
                self.status = None;
                self.status_ticks = 0;
            }
        }
    }

    fn finish_cli(&mut self, ok: bool, text: &str, kind: CliKind) {
        self.log.push(if ok {
            tr().done.into()
        } else {
            tr().cli_failed.into()
        });
        match kind {
            CliKind::Find => {
                self.results = skills::parse_find_output(text);
                self.results_state.select(if self.results.is_empty() {
                    None
                } else {
                    Some(0)
                });
                let message = if self.results.is_empty() {
                    tr().st_no_results.to_string()
                } else {
                    format!("{} {}", self.results.len(), tr().results_word)
                };
                self.log.push(message.clone());
                self.set_status(message, !ok);
            }
            CliKind::Refresh => {
                self.refresh();
                self.set_status(
                    if ok {
                        tr().st_op_done
                    } else {
                        tr().st_op_failed
                    },
                    !ok,
                );
            }
        }
    }
}

fn move_in(state: &mut TableState, len: usize, delta: isize) {
    if len == 0 {
        state.select(None);
        return;
    }
    let current = state.selected().unwrap_or(0) as isize;
    let next = (current + delta).clamp(0, len as isize - 1) as usize;
    state.select(Some(next));
}

fn make_symlink(origin: &Path, destination: &Path) -> std::io::Result<()> {
    if destination.exists() {
        if destination.is_dir() && !destination.is_symlink() {
            std::fs::remove_dir_all(destination)?;
        } else {
            std::fs::remove_file(destination)?;
        }
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(origin, destination)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(origin, destination)
    }
    #[cfg(not(any(unix, windows)))]
    {
        copy_tree(origin, destination)
    }
}

fn copy_tree(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_symlink() {
            let origin = std::fs::read_link(entry.path())?;
            make_symlink(&origin, &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn open_url(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("cmd");
        c.arg("/C").arg("start").arg("");
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = std::process::Command::new("xdg-open");

    command
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
}

pub fn format_date(mtime: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(mtime)
        .format("%d/%m/%y")
        .to_string()
}

pub fn format_datetime(mtime: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(mtime)
        .format("%d %b %Y %H:%M")
        .to_string()
}
