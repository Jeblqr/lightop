use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Cell, Paragraph, Row, Sparkline, Table},
    Frame,
};

// ── Theme Colors ──────────────────────────────────────────────
const CLR_BORDER: Color = Color::DarkGray;
const CLR_TITLE: Color = Color::White;
const CLR_TEXT: Color = Color::Gray;
const CLR_CPU: Color = Color::Cyan;
const CLR_MEM: Color = Color::Green;
const CLR_GPU: Color = Color::Magenta;
const CLR_WARN: Color = Color::Yellow;
const CLR_DANGER: Color = Color::Red;
const CLR_SELECT_BG: Color = Color::Rgb(40, 44, 52);

pub fn render(app: &mut App, frame: &mut Frame) {
    let area = frame.area();

    let mut constraints = vec![
        Constraint::Length(1), // title bar
        Constraint::Length(5), // CPU panel
        Constraint::Length(2), // cores strip
        Constraint::Length(4), // MEM panel
    ];
    if app.show_gpu {
        constraints.push(Constraint::Length(4));
    }
    constraints.push(Constraint::Min(8));  // processes
    constraints.push(Constraint::Length(1)); // help bar

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let mut idx = 0;
    render_title_bar(frame, chunks[idx]); idx += 1;
    render_cpu_panel(app, frame, chunks[idx]); idx += 1;
    render_cores_strip(app, frame, chunks[idx]); idx += 1;
    render_mem_panel(app, frame, chunks[idx]); idx += 1;
    if app.show_gpu {
        render_gpu_panel(app, frame, chunks[idx]); idx += 1;
    }
    render_process_panel(app, frame, chunks[idx]); idx += 1;
    render_help_bar(frame, chunks[idx]);
}

// ── Title Bar ─────────────────────────────────────────────────
fn render_title_bar(frame: &mut Frame, area: Rect) {
    let title = Line::from(vec![
        Span::styled("rustop", Style::default().fg(CLR_CPU).add_modifier(Modifier::BOLD)),
        Span::styled("  ─  ", Style::default().fg(CLR_BORDER)),
        Span::styled("lightweight system monitor", Style::default().fg(CLR_TEXT)),
    ]);
    let para = Paragraph::new(title).alignment(Alignment::Center);
    frame.render_widget(para, area);
}

// ── CPU Panel ─────────────────────────────────────────────────
fn render_cpu_panel(app: &App, frame: &mut Frame, area: Rect) {
    let cpu = app.collector.cpu_total();
    let history = app.collector.cpu_history();

    let inner = area.inner(Margin::new(1, 1));
    let block = Block::default()
        .title(format!(" CPU ─ {:.1}% ", cpu))
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(10)])
        .split(inner);

    // Left: big percentage
    let cpu_color = cpu_color(cpu);
    let label = Paragraph::new(Text::from(vec![
        Line::from("CPU"),
        Line::from(Span::styled(
            format!("{:.1}%", cpu),
            Style::default()
                .fg(cpu_color)
                .add_modifier(Modifier::BOLD),
        )),
    ]))
    .alignment(Alignment::Center);
    frame.render_widget(label, chunks[0]);

    // Right: sparkline (fills 3 rows)
    let data: Vec<u64> = history.iter().map(|&v| v as u64).collect();
    let sparkline = Sparkline::default()
        .data(&data)
        .max(100)
        .style(Style::default().fg(CLR_CPU));
    frame.render_widget(sparkline, chunks[1]);
}

// ── Cores Strip ───────────────────────────────────────────────
fn render_cores_strip(app: &App, frame: &mut Frame, area: Rect) {
    let cores = app.collector.cpu_cores();
    let spans: Vec<Span> = cores
        .iter()
        .enumerate()
        .flat_map(|(i, &usage)| {
            let color = if usage > 80.0 {
                CLR_DANGER
            } else if usage > 50.0 {
                CLR_WARN
            } else {
                CLR_TEXT
            };
            vec![
                Span::styled(
                    format!("{:2}:{:5.1}%", i, usage),
                    Style::default().fg(color),
                ),
                Span::styled(" │ ", Style::default().fg(CLR_BORDER)),
            ]
        })
        .collect();

    let line = Line::from(spans);
    let para = Paragraph::new(Text::from(line))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(para, area);
}

// ── Memory Panel ──────────────────────────────────────────────
fn render_mem_panel(app: &App, frame: &mut Frame, area: Rect) {
    let (used, total, percent) = app.collector.memory();
    let history = app.collector.mem_history();

    let inner = area.inner(Margin::new(1, 1));
    let block = Block::default()
        .title(" Memory ")
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(18), Constraint::Min(10)])
        .split(inner);

    let used_gb = used as f64 / 1024.0 / 1024.0 / 1024.0;
    let total_gb = total as f64 / 1024.0 / 1024.0 / 1024.0;
    let mem_color = if percent > 85.0 {
        CLR_DANGER
    } else if percent > 60.0 {
        CLR_WARN
    } else {
        CLR_MEM
    };

    let label = Paragraph::new(Text::from(vec![
        Line::from(Span::styled(
            format!("{:.1} / {:.1} GB", used_gb, total_gb),
            Style::default().fg(mem_color),
        )),
        Line::from(Span::styled(
            format!("{:.1}%", percent),
            Style::default()
                .fg(mem_color)
                .add_modifier(Modifier::BOLD),
        )),
    ]))
    .alignment(Alignment::Center);
    frame.render_widget(label, chunks[0]);

    let data: Vec<u64> = history.iter().map(|&v| v as u64).collect();
    let sparkline = Sparkline::default()
        .data(&data)
        .max(100)
        .style(Style::default().fg(CLR_MEM));
    frame.render_widget(sparkline, chunks[1]);
}

// ── GPU Panel ─────────────────────────────────────────────────
fn render_gpu_panel(app: &App, frame: &mut Frame, area: Rect) {
    if let Some(gpu) = app.collector.gpu() {
        let history = app.collector.gpu_history();
        let inner = area.inner(Margin::new(1, 1));

        let util_str = gpu
            .utilization
            .map(|u| format!("{:.0}%", u))
            .unwrap_or_else(|| "N/A".to_string());
        let block = Block::default()
            .title(format!(" GPU ─ {} ─ {} ", gpu.name, util_str))
            .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CLR_BORDER));
        frame.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(18), Constraint::Min(10)])
            .split(inner);

        let gpu_color = if gpu.utilization.unwrap_or(0.0) > 80.0 {
            CLR_DANGER
        } else {
            CLR_GPU
        };

        let label = Paragraph::new(Text::from(vec![
            Line::from(Span::styled(
                format!("{:.0} / {:.0} MB", gpu.mem_used_mb, gpu.mem_total_mb),
                Style::default().fg(gpu_color),
            )),
            Line::from(Span::styled(
                util_str,
                Style::default()
                    .fg(gpu_color)
                    .add_modifier(Modifier::BOLD),
            )),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(label, chunks[0]);

        let data: Vec<u64> = history.iter().map(|&v| v as u64).collect();
        let sparkline = Sparkline::default()
            .data(&data)
            .max(100)
            .style(Style::default().fg(CLR_GPU));
        frame.render_widget(sparkline, chunks[1]);
    }
}

// ── Process Panel ─────────────────────────────────────────────
fn render_process_panel(app: &mut App, frame: &mut Frame, area: Rect) {
    let header = Row::new(vec![" PID ", " NAME ", " CPU% ", " MEM% ", " MEM ", " TIME ", " USER ", " COMMAND "])
        .style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(CLR_TITLE)
                .bg(Color::Black),
        )
        .height(1);

    let rows: Vec<Row> = app
        .processes
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let is_selected = Some(idx) == app.table_state.selected();
            let style = if is_selected {
                Style::default()
                    .bg(CLR_SELECT_BG)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else if p.cpu_percent > 50.0 {
                Style::default().fg(CLR_DANGER)
            } else if p.cpu_percent > 20.0 {
                Style::default().fg(CLR_WARN)
            } else if idx % 2 == 0 {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(CLR_TEXT)
            };

            let time_str = format_duration(p.run_time);
            let mem_str = if p.mem_mb > 1024 {
                format!("{:.1}G", p.mem_mb as f64 / 1024.0)
            } else {
                format!("{}M", p.mem_mb)
            };

            let cmd_display = if p.cmd.len() > 36 {
                format!("{}...", &p.cmd[..33])
            } else {
                p.cmd.clone()
            };

            Row::new(vec![
                Cell::from(format!(" {} ", p.pid)),
                Cell::from(format!(" {} ", p.name)),
                Cell::from(format!(" {:.1} ", p.cpu_percent)),
                Cell::from(format!(" {:.1} ", p.mem_percent)),
                Cell::from(format!(" {} ", mem_str)),
                Cell::from(format!(" {} ", time_str)),
                Cell::from(format!(" {} ", p.user)),
                Cell::from(format!(" {} ", cmd_display)),
            ])
            .style(style)
            .height(1)
        })
        .collect();

    let widths = [
        Constraint::Length(8),
        Constraint::Length(13),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(9),
        Constraint::Length(11),
        Constraint::Min(12),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(CLR_BORDER))
                .title(" Processes ")
                .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
        )
        .column_spacing(0)
        .row_highlight_style(
            Style::default()
                .bg(CLR_SELECT_BG)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

// ── Help Bar ──────────────────────────────────────────────────
fn render_help_bar(frame: &mut Frame, area: Rect) {
    let help = Line::from(vec![
        Span::styled("q", Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
        Span::styled(" quit  ", Style::default().fg(CLR_TEXT)),
        Span::styled("↑k", Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
        Span::styled(" up  ", Style::default().fg(CLR_TEXT)),
        Span::styled("↓j", Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
        Span::styled(" down", Style::default().fg(CLR_TEXT)),
    ]);
    let para = Paragraph::new(help)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(para, area);
}

// ── Helpers ───────────────────────────────────────────────────
fn cpu_color(usage: f64) -> Color {
    if usage > 80.0 {
        CLR_DANGER
    } else if usage > 50.0 {
        CLR_WARN
    } else {
        CLR_CPU
    }
}

fn format_duration(d: std::time::Duration) -> String {
    let secs = d.as_secs();
    let mins = secs / 60;
    let hours = mins / 60;
    let days = hours / 24;

    if days > 0 {
        format!("{}d {:02}:{:02}", days, hours % 24, mins % 60)
    } else {
        format!("{:02}:{:02}:{:02}", hours, mins % 60, secs % 60)
    }
}
