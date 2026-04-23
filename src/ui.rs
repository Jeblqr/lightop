use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Sparkline, Table, Wrap},
    Frame,
};

// ── Theme Colors ──────────────────────────────────────────────
const CLR_BORDER: Color = Color::DarkGray;
const CLR_TITLE: Color = Color::White;
const CLR_TEXT: Color = Color::Gray;
const CLR_CPU: Color = Color::Cyan;
const CLR_MEM: Color = Color::Green;
const CLR_GPU: Color = Color::Magenta;
const CLR_NET_RX: Color = Color::Blue;
const CLR_NET_TX: Color = Color::Yellow;
const CLR_WARN: Color = Color::Yellow;
const CLR_DANGER: Color = Color::Red;
const CLR_SELECT_BG: Color = Color::Rgb(40, 44, 52);

pub fn render(app: &mut App, frame: &mut Frame) {
    let area = frame.area();

    let mut constraints = vec![
        Constraint::Length(1), // title bar
        Constraint::Length(6), // CPU panel
        Constraint::Length(2), // cores strip
        Constraint::Length(5), // MEM panel
    ];
    if app.show_gpu {
        constraints.push(Constraint::Length(5));
    }
    constraints.push(Constraint::Length(5)); // network panel
    constraints.push(Constraint::Min(6));    // processes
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
    render_net_panel(app, frame, chunks[idx]); idx += 1;
    render_process_panel(app, frame, chunks[idx]); idx += 1;
    render_help_bar(frame, chunks[idx]);

    if app.show_detail {
        render_detail_modal(app, frame, area);
    }
}

// ── Title Bar ─────────────────────────────────────────────────
fn render_title_bar(frame: &mut Frame, area: Rect) {
    let title = Line::from(vec![
        Span::styled("lightop", Style::default().fg(CLR_CPU).add_modifier(Modifier::BOLD)),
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

    // Right: sparkline (fills 4 rows)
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

// ── Network Panel ─────────────────────────────────────────────
fn render_net_panel(app: &App, frame: &mut Frame, area: Rect) {
    let rx_history = app.collector.net_rx_history();
    let tx_history = app.collector.net_tx_history();
    let rx_max = app.collector.net_rx_max();
    let tx_max = app.collector.net_tx_max();

    let rx_current = rx_history.back().copied().unwrap_or(0.0);
    let tx_current = tx_history.back().copied().unwrap_or(0.0);

    let block = Block::default()
        .title(" Network ")
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(block, area);

    let inner = area.inner(Margin::new(1, 1));

    // Decide layout based on width: side-by-side if wide enough, else stacked
    let wide = inner.width >= 60;
    let dir = if wide {
        Direction::Horizontal
    } else {
        Direction::Vertical
    };

    let chunks = Layout::default()
        .direction(dir)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    // RX (download)
    let rx_data: Vec<u64> = rx_history
        .iter()
        .map(|&v| (v / rx_max * 100.0) as u64)
        .collect();
    let rx_label = format!("▼ {}", format_bytes_per_sec(rx_current));
    render_net_half(frame, chunks[0], "RX", &rx_label, &rx_data, rx_max, CLR_NET_RX);

    // TX (upload)
    let tx_data: Vec<u64> = tx_history
        .iter()
        .map(|&v| (v / tx_max * 100.0) as u64)
        .collect();
    let tx_label = format!("▲ {}", format_bytes_per_sec(tx_current));
    render_net_half(frame, chunks[1], "TX", &tx_label, &tx_data, tx_max, CLR_NET_TX);
}

fn render_net_half(
    frame: &mut Frame,
    area: Rect,
    _name: &str,
    label: &str,
    data: &[u64],
    _max_val: f64,
    color: Color,
) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(10), Constraint::Min(4)])
        .split(area);

    let label_para = Paragraph::new(Text::from(vec![
        Line::from(Span::styled(
            label,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )),
    ]))
    .alignment(Alignment::Left);
    frame.render_widget(label_para, chunks[0]);

    let sparkline = Sparkline::default()
        .data(data)
        .max(100)
        .style(Style::default().fg(color));
    frame.render_widget(sparkline, chunks[1]);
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
            // Determine base text color by CPU usage
            let base_fg = if p.cpu_percent > 50.0 {
                CLR_DANGER
            } else if p.cpu_percent > 20.0 {
                CLR_WARN
            } else if idx % 2 == 0 {
                Color::White
            } else {
                CLR_TEXT
            };

            let style = if is_selected {
                Style::default()
                    .bg(CLR_SELECT_BG)
                    .fg(base_fg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(base_fg)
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
        .row_highlight_style(Style::default().bg(CLR_SELECT_BG))
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

// ── Detail Modal ──────────────────────────────────────────────
fn render_detail_modal(app: &App, frame: &mut Frame, area: Rect) {
    let popup_area = centered_rect(70, 70, area);

    // Dim the background
    frame.render_widget(Clear, popup_area);

    let pid = match app.detail_pid {
        Some(p) => p,
        None => return,
    };

    let p = match app.processes.iter().find(|p| p.pid == pid) {
        Some(p) => p,
        None => {
            let msg = Paragraph::new("Process has exited")
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .title(" Process Detail ")
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(CLR_BORDER))
                        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
                );
            frame.render_widget(msg, popup_area);
            return;
        }
    };

    let block = Block::default()
        .title(format!(" Process Detail: {} ", p.name))
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(block.clone(), popup_area);

    let inner = popup_area.inner(Margin::new(1, 1));
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(5)])
        .split(inner);

    // Info block
    let time_str = format_duration(p.run_time);
    let mem_str = if p.mem_mb > 1024 {
        format!("{:.1} GB", p.mem_mb as f64 / 1024.0)
    } else {
        format!("{} MB", p.mem_mb)
    };

    let cpu_color = cpu_color(p.cpu_percent);
    let mem_color = if p.mem_percent > 85.0 {
        CLR_DANGER
    } else if p.mem_percent > 60.0 {
        CLR_WARN
    } else {
        CLR_MEM
    };

    let info_text = Text::from(vec![
        Line::from(vec![
            Span::styled("PID:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(format!("{}", p.pid), Style::default().fg(Color::White)),
            Span::styled("   User:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(p.user.clone(), Style::default().fg(Color::White)),
            Span::styled("   Time:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(time_str.clone(), Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("CPU:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(
                format!("{:.1}%", p.cpu_percent),
                Style::default().fg(cpu_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled("   MEM:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(
                format!("{:.1}%", p.mem_percent),
                Style::default().fg(mem_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled("   RSS:  ", Style::default().fg(CLR_TEXT)),
            Span::styled(mem_str, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("CMD:  ", Style::default().fg(CLR_TEXT)),
        ]),
    ]);

    let cmd_text = Paragraph::new(Text::from(vec![Line::from(Span::styled(
        p.cmd.clone(),
        Style::default().fg(Color::White),
    ))]))
    .wrap(Wrap { trim: true });

    let info_para = Paragraph::new(info_text);

    let info_area = chunks[0];
    let info_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(1)])
        .split(info_area);
    frame.render_widget(info_para, info_chunks[0]);
    frame.render_widget(cmd_text, info_chunks[1]);

    // Charts block
    let chart_area = chunks[1];
    let wide = chart_area.width >= 60;
    let chart_dir = if wide {
        Direction::Horizontal
    } else {
        Direction::Vertical
    };
    let chart_chunks = Layout::default()
        .direction(chart_dir)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chart_area);

    // CPU history — dynamic max so multi-core processes (>100%) don't flatline
    let cpu_max_raw = app
        .detail_cpu_history
        .iter()
        .copied()
        .fold(0.0f64, f64::max)
        * 1.2;
    let cpu_max = cpu_max_raw.max(1.0) as u64;
    let cpu_data: Vec<u64> = app
        .detail_cpu_history
        .iter()
        .map(|&v| v as u64)
        .collect();
    let cpu_block = Block::default()
        .title(format!(" CPU% (max {}) ", cpu_max_raw.max(1.0) as u64))
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(cpu_block.clone(), chart_chunks[0]);
    let cpu_inner = chart_chunks[0].inner(Margin::new(1, 1));
    let cpu_spark = Sparkline::default()
        .data(&cpu_data)
        .max(cpu_max)
        .style(Style::default().fg(CLR_CPU));
    frame.render_widget(cpu_spark, cpu_inner);

    // MEM history — dynamic max so low-memory processes remain visible
    let mem_max_raw = app
        .detail_mem_history
        .iter()
        .copied()
        .fold(0.0f64, f64::max)
        * 1.2;
    let mem_max = mem_max_raw.max(1.0) as u64;
    let mem_data: Vec<u64> = app
        .detail_mem_history
        .iter()
        .map(|&v| v as u64)
        .collect();
    let mem_block = Block::default()
        .title(format!(" MEM% (max {}) ", mem_max_raw.max(1.0) as u64))
        .title_style(Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CLR_BORDER));
    frame.render_widget(mem_block.clone(), chart_chunks[1]);
    let mem_inner = chart_chunks[1].inner(Margin::new(1, 1));
    let mem_spark = Sparkline::default()
        .data(&mem_data)
        .max(mem_max)
        .style(Style::default().fg(CLR_MEM));
    frame.render_widget(mem_spark, mem_inner);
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
        Span::styled("  Enter", Style::default().fg(CLR_TITLE).add_modifier(Modifier::BOLD)),
        Span::styled(" detail", Style::default().fg(CLR_TEXT)),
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

fn format_bytes_per_sec(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1_000_000_000.0 {
        format!("{:.2} GB/s", bytes_per_sec / 1_000_000_000.0)
    } else if bytes_per_sec >= 1_000_000.0 {
        format!("{:.2} MB/s", bytes_per_sec / 1_000_000.0)
    } else if bytes_per_sec >= 1_000.0 {
        format!("{:.2} KB/s", bytes_per_sec / 1_000.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
