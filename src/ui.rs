//! Rendering.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Cell, Clear, Padding, Paragraph, Row, Table, Wrap};

use crate::app::{self, App, Focus, Modal, Tab};
use crate::i18n::s as tr;
use crate::skills::{self, Skill};

const ACCENT: Color = Color::Cyan;
const MUTED: Color = Color::DarkGray;
const TEXT: Color = Color::White;
const GREEN: Color = Color::Green;
const RED: Color = Color::Red;
const YELLOW: Color = Color::Yellow;

fn dim() -> Style {
    Style::new().fg(MUTED)
}

fn accent() -> Style {
    Style::new().fg(ACCENT)
}

fn root_color(root: &str) -> Color {
    match root {
        "opencode" => Color::Cyan,
        "agents" => Color::Green,
        "claude" => Color::Magenta,
        "codex" => Color::Yellow,
        // Project-scoped roots: same hues, lighter to tell them apart.
        "proj-opencode" => Color::LightCyan,
        "proj-agents" => Color::LightGreen,
        "proj-claude" => Color::LightMagenta,
        _ => Color::LightYellow,
    }
}

fn rounded(style: Style) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(style)
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .split(area);

    draw_header(f, app, chunks[0]);
    match app.tab {
        Tab::Local => draw_local(f, app, chunks[1]),
        Tab::Remote => draw_remote(f, app, chunks[1]),
    }
    draw_footer(f, app, chunks[2]);
    draw_modal(f, app, area);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(area);
    let top = Layout::horizontal([Constraint::Fill(1), Constraint::Length(6)]).split(rows[0]);
    let title = Line::from(vec![
        Span::styled("◆ ", accent()),
        Span::styled(
            "Skill Manager",
            Style::new().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   opencode · agents · claude · codex", dim()),
    ]);
    f.render_widget(Paragraph::new(title), top[0]);
    let clock = chrono::Local::now().format("%H:%M").to_string();
    f.render_widget(
        Paragraph::new(Span::styled(clock, dim())).alignment(Alignment::Right),
        top[1],
    );

    let preset = if app.agents.preset.is_empty() {
        "preset: —".to_string()
    } else {
        format!("preset: {}", app.agents.preset)
    };
    let preset_width = (preset.chars().count() as u16).min(area.width / 2);
    let second =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(preset_width)]).split(rows[1]);
    let tabs = Line::from(vec![
        tab_pill(tr().tab_local, app.tab == Tab::Local),
        Span::raw("  "),
        tab_pill(tr().tab_search, app.tab == Tab::Remote),
        Span::styled(tr().tab_switch, dim()),
    ]);
    f.render_widget(Paragraph::new(tabs), second[0]);
    f.render_widget(
        Paragraph::new(Span::styled(preset, dim())).alignment(Alignment::Right),
        second[1],
    );
}

fn tab_pill(label: &str, active: bool) -> Span<'static> {
    if active {
        Span::styled(
            label.to_string(),
            Style::new()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(label.to_string(), Style::new().fg(MUTED))
    }
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let hints: &[(&str, &str)] = if app.modal.is_some() {
        match app.modal {
            Some(Modal::Delete { .. }) => &[("y", tr().k_delete), ("esc", tr().k_cancel)],
            Some(Modal::Origin { .. }) => &[
                ("↑↓", tr().k_choose),
                (tr().k_enter, tr().k_apply),
                ("esc", tr().k_cancel),
            ],
            _ => &[
                ("↑↓", tr().k_choose),
                (tr().k_enter, tr().k_copy),
                ("esc", tr().k_cancel),
            ],
        }
    } else {
        match app.focus {
            Focus::Filter => &[(tr().k_enter, tr().k_table), ("esc", tr().k_table)],
            Focus::Search => &[(tr().k_enter, tr().k_search), ("esc", tr().k_results)],
            Focus::Table => {
                if area.width >= 120 {
                    &[
                        ("q", tr().k_quit),
                        ("r", tr().k_reload),
                        ("d", tr().k_delete),
                        ("c", tr().k_copy),
                        ("s", tr().k_origin),
                        ("e", tr().k_edit),
                        ("u", tr().k_update),
                        ("/", tr().k_filter),
                        ("f", tr().k_search),
                    ]
                } else {
                    &[
                        ("q", tr().k_quit),
                        ("d", tr().k_delete),
                        ("c", tr().k_copy),
                        ("s", tr().k_origin),
                        ("e", tr().k_edit),
                        ("/", tr().k_filter),
                    ]
                }
            }
            Focus::Results => &[
                ("q", tr().k_quit),
                ("i", tr().k_install),
                ("o", tr().k_open_url),
                ("f", tr().k_search),
                ("/", tr().k_filter),
                ("Tab", tr().k_switch),
            ],
        }
    };

    let has_right = app.status.is_some() || app.cli_running;
    if has_right && area.width < 100 {
        let right = footer_right(app);
        f.render_widget(Paragraph::new(right).alignment(Alignment::Right), area);
        return;
    }

    let right_width = if has_right { 40 } else { 0 };
    let cols =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(right_width)]).split(area);
    f.render_widget(Paragraph::new(hints_line(hints)), cols[0]);
    if has_right {
        f.render_widget(
            Paragraph::new(footer_right(app)).alignment(Alignment::Right),
            cols[1],
        );
    }
}

fn footer_right(app: &App) -> Line<'static> {
    if let Some((message, error)) = &app.status {
        Line::from(Span::styled(
            message.clone(),
            Style::new().fg(if *error { RED } else { GREEN }),
        ))
    } else if app.cli_running {
        Line::from(Span::styled(tr().npx_running, dim()))
    } else {
        Line::from("")
    }
}

fn hints_line(hints: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, label)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(
            (*key).to_string(),
            Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(format!(" {label}"), dim()));
    }
    Line::from(spans)
}

fn draw_filter(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus == Focus::Filter;
    let block = rounded(if focused { accent() } else { dim() }).title(Span::styled(
        tr().filter_title,
        if focused { accent() } else { dim() },
    ));
    let inner = block.inner(area);
    let value = app.filter.value();
    let shown = if value.is_empty() && !focused {
        Span::styled(
            tr().filter_placeholder,
            Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
        )
    } else {
        Span::styled(value, Style::new().fg(TEXT))
    };
    let line = Line::from(vec![Span::styled("/ ", accent()), shown]);
    f.render_widget(Paragraph::new(line).block(block), area);
    if focused && app.modal.is_none() {
        let cursor = app.filter.value().chars().take(app.filter.cursor()).count() as u16;
        let x = inner.x + 2 + cursor;
        if x < inner.x + inner.width {
            f.set_cursor_position((x, inner.y));
        }
    }
}

fn draw_local(f: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(3)]).split(area);
    draw_filter(f, app, chunks[0]);
    let cols = Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(chunks[1]);
    draw_local_table(f, app, cols[0]);
    draw_detail(f, app, cols[1]);
}

fn draw_local_table(f: &mut Frame, app: &mut App, area: Rect) {
    let focused = app.focus == Focus::Table;
    let origin_label = app
        .origin
        .as_deref()
        .map(skills::root_label)
        .unwrap_or(tr().all_word);
    let block = rounded(if focused { accent() } else { dim() }).title(Span::styled(
        format!(
            " {} ({}) · {}: {} ",
            tr().skills_title,
            app.filtered.len(),
            tr().origin_word,
            origin_label
        ),
        if focused { accent() } else { dim() },
    ));

    let header = Row::new([
        tr().col_skill,
        tr().col_origin,
        tr().col_agents,
        tr().col_modified,
    ])
    .style(Style::new().fg(MUTED).add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = app
        .filtered
        .iter()
        .filter_map(|index| app.all_skills.get(*index))
        .map(|skill| local_row(skill, app))
        .collect();

    let widths = [
        Constraint::Fill(1),
        Constraint::Length(13),
        Constraint::Length(6),
        Constraint::Length(10),
    ];
    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .row_highlight_style(
            Style::new()
                .bg(Color::Rgb(24, 48, 56))
                .fg(TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    f.render_stateful_widget(table, area, &mut app.local_state);
}

fn local_row(skill: &Skill, app: &App) -> Row<'static> {
    let mut name = vec![
        Span::styled("● ", Style::new().fg(root_color(&skill.root))),
        Span::styled(skill.name.clone(), Style::new().fg(TEXT)),
    ];
    let copies = skills::duplicates(skill, &app.all_skills).len();
    if copies > 0 {
        name.push(Span::styled(
            format!(" (+{} {})", copies, tr().copies_word),
            Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
        ));
    }
    let accessors = app.agents.accessors(&skill.name).len();
    let agents = format!("{accessors}/{}", app.agents.names.len());
    Row::new(vec![
        Cell::from(Line::from(name)),
        Cell::from(Span::styled(
            skills::root_label(&skill.root),
            Style::new().fg(root_color(&skill.root)),
        )),
        Cell::from(Span::styled(agents, dim())),
        Cell::from(Span::styled(app::format_date(skill.mtime), dim())),
    ])
}

fn draw_detail(f: &mut Frame, app: &App, area: Rect) {
    let block = rounded(dim())
        .title(Span::styled(tr().detail_title, dim()))
        .padding(Padding::horizontal(1));
    let mut lines: Vec<Line> = Vec::new();
    if let Some(skill) = app.selected_skill() {
        lines.push(Line::from(vec![
            Span::styled(
                skill.name.clone(),
                Style::new().fg(TEXT).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  ({})", skills::root_label(&skill.root)),
                Style::new().fg(root_color(&skill.root)),
            ),
        ]));
        lines.push(Line::from(""));
        if skill.description.is_empty() {
            lines.push(Line::from(Span::styled(
                tr().no_description,
                dim().add_modifier(Modifier::ITALIC),
            )));
        } else {
            lines.push(Line::from(skill.description.clone()));
        }
        lines.push(Line::from(Span::styled(
            skill.path.display().to_string(),
            dim(),
        )));
        lines.push(Line::from(Span::styled(
            app::format_datetime(skill.mtime),
            dim(),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr().agents_title,
            accent().add_modifier(Modifier::BOLD),
        )));
        for agent in &app.agents.names {
            let visible = app.agents.visible(agent, &skill.name);
            lines.push(Line::from(vec![
                Span::raw(" "),
                Span::styled(
                    if visible { "●" } else { "○" },
                    Style::new().fg(if visible { GREEN } else { RED }),
                ),
                Span::raw(" "),
                Span::styled(
                    agent.clone(),
                    Style::new().fg(if visible { TEXT } else { MUTED }),
                ),
            ]));
        }
        let accessors = app.agents.accessors(&skill.name);
        lines.push(Line::from(Span::styled(
            format!(
                "{}: {}",
                tr().visible_to,
                if accessors.is_empty() {
                    tr().nobody.to_string()
                } else {
                    accessors.join(", ")
                }
            ),
            dim(),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            tr().empty_list,
            dim().add_modifier(Modifier::ITALIC),
        )));
    }
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_remote(f: &mut Frame, app: &mut App, area: Rect) {
    let log_height = if area.height >= 18 {
        10
    } else {
        (area.height / 3).max(3)
    };
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(log_height),
    ])
    .split(area);

    draw_search(f, app, chunks[0]);
    draw_results(f, app, chunks[1]);
    draw_log(f, app, chunks[2]);
}

fn draw_search(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus == Focus::Search;
    let block = rounded(if focused { accent() } else { dim() }).title(Span::styled(
        tr().search_title,
        if focused { accent() } else { dim() },
    ));
    let inner = block.inner(area);
    let value = app.search.value();
    let shown = if value.is_empty() && !focused {
        Span::styled(
            tr().search_placeholder,
            Style::new().fg(MUTED).add_modifier(Modifier::ITALIC),
        )
    } else {
        Span::styled(value, Style::new().fg(TEXT))
    };
    let line = Line::from(vec![Span::styled("⌕ ", accent()), shown]);
    f.render_widget(Paragraph::new(line).block(block), area);
    if focused && app.modal.is_none() {
        let cursor = app.search.value().chars().take(app.search.cursor()).count() as u16;
        let x = inner.x + 2 + cursor;
        if x < inner.x + inner.width {
            f.set_cursor_position((x, inner.y));
        }
    }
}

fn draw_results(f: &mut Frame, app: &mut App, area: Rect) {
    let focused = app.focus == Focus::Results;
    let block = rounded(if focused { accent() } else { dim() }).title(Span::styled(
        format!(" {} ({}) ", tr().results_title, app.results.len()),
        if focused { accent() } else { dim() },
    ));

    if app.results.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled(
                "Nessun risultato. Premi f e invio per cercare.",
                dim().add_modifier(Modifier::ITALIC),
            ))
            .block(block)
            .alignment(Alignment::Center),
            area,
        );
        return;
    }

    let header = Row::new(["SKILL", "REPO", "INSTALLS"])
        .style(Style::new().fg(MUTED).add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = app
        .results
        .iter()
        .map(|result| {
            let (short, repo) = match result.pkg.split_once('@') {
                Some((short, repo)) => (short.to_string(), repo.to_string()),
                None => (result.pkg.clone(), String::new()),
            };
            Row::new(vec![
                Cell::from(Span::styled(short, Style::new().fg(TEXT))),
                Cell::from(Span::styled(repo, Style::new().fg(ACCENT))),
                Cell::from(Span::styled(result.installs.clone(), dim())),
            ])
        })
        .collect();
    let widths = [
        Constraint::Fill(1),
        Constraint::Length(16),
        Constraint::Length(9),
    ];
    let table = Table::new(rows, widths)
        .header(header)
        .block(block)
        .row_highlight_style(
            Style::new()
                .bg(Color::Rgb(24, 48, 56))
                .fg(TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    f.render_stateful_widget(table, area, &mut app.results_state);
}

fn draw_log(f: &mut Frame, app: &App, area: Rect) {
    let title = if app.cli_running {
        Span::styled(format!(" {} · {} ", tr().cli_title, tr().running), accent())
    } else {
        Span::styled(format!(" {} ", tr().cli_title), dim())
    };
    let block = rounded(dim()).title(title);
    let height = block.inner(area).height as usize;
    let start = app.log.len().saturating_sub(height);
    let lines: Vec<Line> = app.log[start..]
        .iter()
        .map(|text| Line::from(Span::styled(text.clone(), log_style(text))))
        .collect();
    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn log_style(text: &str) -> Style {
    if text.starts_with("$ ") {
        Style::new().fg(ACCENT)
    } else if text.starts_with('✓') {
        Style::new().fg(GREEN)
    } else if text.starts_with('✗') || text.starts_with("errore:") || text.starts_with("error:") {
        Style::new().fg(RED)
    } else if text.starts_with("Nessun risultato") {
        Style::new().fg(YELLOW)
    } else {
        Style::new().fg(Color::Gray)
    }
}

fn draw_modal(f: &mut Frame, app: &mut App, area: Rect) {
    match app.modal {
        Some(Modal::Delete { skill }) => draw_delete_modal(f, app, area, skill),
        Some(Modal::Copy { skill, target }) => draw_copy_modal(f, app, area, skill, target),
        Some(Modal::Origin { cursor }) => draw_origin_modal(f, app, area, cursor),
        None => {}
    }
}

fn draw_delete_modal(f: &mut Frame, app: &App, area: Rect, skill: usize) {
    let Some(entry) = app.all_skills.get(skill) else {
        return;
    };
    let copies = skills::duplicates(entry, &app.all_skills);
    let mut lines = vec![
        Line::from(Span::styled(
            format!("{} '{}'?", tr().m_delete_question, entry.name),
            Style::new().fg(RED).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(entry.path.display().to_string(), dim())),
    ];
    if !copies.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr().m_copies_warning,
            Style::new().fg(YELLOW).add_modifier(Modifier::BOLD),
        )));
        for copy in copies.iter().take(4) {
            lines.push(Line::from(Span::styled(
                format!("  • {}", copy.path.display()),
                Style::new().fg(YELLOW),
            )));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(tr().m_delete_keys, dim())));

    let width = area.width.saturating_sub(8).min(78);
    let height = (lines.len() as u16 + 4).min(area.height);
    let rect = centered(area, width, height);
    f.render_widget(Clear, rect);
    let block = rounded(Style::new().fg(RED))
        .title(Span::styled(
            tr().m_delete_title,
            Style::new().fg(RED).add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::new(2, 2, 1, 1));
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        rect,
    );
}

fn draw_origin_modal(f: &mut Frame, app: &App, area: Rect, cursor: usize) {
    let options = app.origin_options();
    let width = area.width.saturating_sub(8).min(60);
    let height = ((options.len() as u16) + 6).min(area.height);
    let rect = centered(area, width, height);
    f.render_widget(Clear, rect);

    let block = rounded(accent())
        .title(Span::styled(
            tr().m_origin_title,
            accent().add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::horizontal(2));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(inner);

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(tr().m_origin_hint, dim()))),
        rows[0],
    );

    let mut lines = Vec::new();
    for (i, (_, label, count)) in options.iter().enumerate() {
        let selected = i == cursor;
        let marker = if selected { "› " } else { "  " };
        let style = if selected {
            Style::new()
                .fg(Color::Black)
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(TEXT)
        };
        lines.push(Line::from(Span::styled(
            format!("{marker}{label:<20} {count:>4}"),
            style,
        )));
    }
    f.render_widget(Paragraph::new(lines), rows[1]);

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(tr().m_origin_keys, dim())))
            .alignment(Alignment::Center),
        rows[2],
    );
}

fn draw_copy_modal(f: &mut Frame, app: &mut App, area: Rect, skill: usize, target: usize) {
    let Some(entry) = app.all_skills.get(skill) else {
        return;
    };
    let targets = app.copy_targets(&entry.root);
    let width = area.width.saturating_sub(8).min(84);
    let height = ((targets.len() as u16) + 6).min(area.height);
    let rect = centered(area, width, height);
    f.render_widget(Clear, rect);

    let block = rounded(accent())
        .title(Span::styled(
            tr().m_copy_title,
            accent().add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::horizontal(2));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let rows = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(inner);

    let header = Line::from(vec![
        Span::styled(
            format!("{} '{}' {}:", tr().m_copy_verb, entry.name, tr().m_copy_to),
            Style::new().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(tr().m_copy_keys, dim()),
    ]);
    f.render_widget(Paragraph::new(header), rows[0]);

    let items: Vec<Row> = targets
        .iter()
        .map(|(label, path)| {
            let exists = path
                .join(entry.path.file_name().unwrap_or_default())
                .exists();
            let mut spans = vec![Span::styled(
                format!("{label}  —  {}", path.display()),
                Style::new().fg(TEXT),
            )];
            if exists {
                spans.push(Span::styled(
                    tr().m_copy_overwrite,
                    Style::new().fg(YELLOW).add_modifier(Modifier::BOLD),
                ));
            }
            Row::new(vec![Cell::from(Line::from(spans))])
        })
        .collect();
    let table = Table::new(items, [Constraint::Fill(1)])
        .row_highlight_style(
            Style::new()
                .bg(Color::Rgb(24, 48, 56))
                .fg(TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    if app.copy_state.selected() != Some(target) {
        app.copy_state.select(Some(target));
    }
    f.render_stateful_widget(table, rows[1], &mut app.copy_state);

    f.render_widget(
        Paragraph::new(Span::styled(tr().m_copy_nav_keys, dim())),
        rows[2],
    );
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.max(24).min(area.width);
    let height = height.max(5).min(area.height);
    Rect {
        x: area.x + (area.width.saturating_sub(width)) / 2,
        y: area.y + (area.height.saturating_sub(height)) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn origin_filter_narrows_rows() {
        use crate::app::App;
        let mut app = App::new();
        let agents = app.all_skills.iter().filter(|s| s.root == "agents").count();
        app.origin = Some("agents".to_string());
        app.apply_filter();
        assert_eq!(app.filtered.len(), agents);
        assert!(
            app.filtered
                .iter()
                .all(|i| app.all_skills[*i].root == "agents")
        );
        let options = app.origin_options();
        assert!(!options.is_empty());
        assert!(options[0].0.is_none());
        app.origin = None;
        app.apply_filter();
        assert_eq!(app.filtered.len(), app.all_skills.len());
    }

    use super::*;
    use std::path::PathBuf;
    use std::time::SystemTime;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent};

    use crate::skills::{Agents, Skill};

    fn demo_app() -> App {
        App::demo(
            vec![
                Skill {
                    name: "alpha-skill".into(),
                    path: PathBuf::from("/tmp/opencode/alpha-skill"),
                    root: "opencode".into(),
                    description: "Handles alpha work".into(),
                    mtime: SystemTime::UNIX_EPOCH,
                },
                Skill {
                    name: "beta-skill".into(),
                    path: PathBuf::from("/tmp/agents/beta-skill"),
                    root: "agents".into(),
                    description: "Handles beta work".into(),
                    mtime: SystemTime::UNIX_EPOCH,
                },
            ],
            Agents::default(),
        )
    }

    fn render(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        terminal.draw(|frame| draw(frame, app)).expect("draw");
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn initial_frame_renders_all_panes() {
        let mut app = demo_app();
        let screen = render(&mut app, 100, 30);
        for expected in [
            "Skill Manager",
            "Locali",
            tr().k_search,
            "Skill installate",
            "Dettaglio",
            "Filtro",
            "alpha-skill",
            "beta-skill",
            tr().agents_title,
            tr().k_quit,
        ] {
            assert!(
                screen.contains(expected),
                "missing {expected:?} in:\n{screen}"
            );
        }
    }

    #[test]
    fn filter_changes_table_rows() {
        let mut app = demo_app();
        let before = render(&mut app, 100, 30);
        assert!(before.contains("beta-skill"));

        app.focus = Focus::Filter;
        for c in "alpha".chars() {
            app.on_key(KeyEvent::from(KeyCode::Char(c)));
        }
        assert_eq!(app.filtered.len(), 1);

        let after = render(&mut app, 100, 30);
        assert!(after.contains("alpha-skill"));
        assert!(
            !after.contains("beta-skill"),
            "filtered row still shown:\n{after}"
        );
    }

    #[test]
    fn switching_tabs_renders_search_input() {
        let mut app = demo_app();
        app.tab = Tab::Remote;
        app.focus = Focus::Search;
        let screen = render(&mut app, 100, 30);
        for expected in ["Cerca su skills.sh", tr().k_results, "CLI"] {
            assert!(
                screen.contains(expected),
                "missing {expected:?} in:\n{screen}"
            );
        }
    }

    #[test]
    fn delete_modal_renders() {
        let mut app = demo_app();
        app.local_state.select(Some(0));
        app.on_key(KeyEvent::from(KeyCode::Char('d')));
        let screen = render(&mut app, 100, 30);
        for expected in ["Elimina skill", "Eliminare 'alpha-skill'?", "y = elimina"] {
            assert!(
                screen.contains(expected),
                "missing {expected:?} in:\n{screen}"
            );
        }
    }

    #[test]
    fn small_terminal_renders_and_resizes() {
        let mut app = demo_app();
        let small = render(&mut app, 80, 24);
        for expected in ["Skill installate", "alpha-skill", "Dettaglio", "Filtro"] {
            assert!(
                small.contains(expected),
                "missing {expected:?} in:\n{small}"
            );
        }
        let large = render(&mut app, 120, 40);
        assert!(large.contains("alpha-skill"));
        assert!(large.contains("beta-skill"));
    }

    #[test]
    fn empty_state_renders_without_panics() {
        let mut app = App::demo(Vec::new(), Agents::default());
        let screen = render(&mut app, 80, 24);
        assert!(screen.contains(tr().empty_list));
        assert!(screen.contains("Skill installate (0)"));
    }

    #[test]
    fn copy_modal_lists_other_roots() {
        let mut app = demo_app();
        app.local_state.select(Some(0));
        app.open_copy();
        let screen = render(&mut app, 100, 30);
        assert!(screen.contains("Copia skill"));
        assert!(screen.contains("Copia 'alpha-skill' in:"));
        assert!(screen.contains(".agents  —"));
        assert!(screen.contains("invio = copia"));
    }
    #[test]
    fn origin_filter_uses_synthetic_skills() {
        use crate::app::App;
        use crate::skills::{Agents, Skill};
        use std::time::SystemTime;

        let skill = |name: &str, root: &str| Skill {
            name: name.to_string(),
            path: std::path::PathBuf::from(format!("/demo/{root}/{name}")),
            root: root.to_string(),
            description: String::new(),
            mtime: SystemTime::UNIX_EPOCH,
        };
        let mut app = App::demo(
            vec![
                skill("alpha", "opencode"),
                skill("beta", "opencode"),
                skill("gamma", "agents"),
            ],
            Agents::default(),
        );

        app.origin = Some("agents".to_string());
        app.apply_filter();
        assert_eq!(app.filtered.len(), 1);

        let options = app.origin_options();
        assert!(
            options
                .iter()
                .any(|(id, _, n)| id.as_deref() == Some("agents") && *n == 1)
        );
        assert!(options.iter().any(|(id, _, n)| id.is_none() && *n == 3));

        app.origin = None;
        app.apply_filter();
        assert_eq!(app.filtered.len(), 3);
    }
}
