mod app;
mod system;
mod ui;

use app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{io, time::Duration};

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && (args[1] == "-h" || args[1] == "--help") {
        println!("lightop - TUI system monitor");
        println!();
        println!("Usage: lightop [OPTIONS]");
        println!();
        println!("Options:");
        println!("  -h, --help    Print help");
        println!();
        println!("Keys:");
        println!("  q             Quit");
        println!("  ↑/k           Move up");
        println!("  ↓/j           Move down");
        println!("  Enter         Toggle process detail");
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    app.refresh();

    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {:?}", err);
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    let tick_rate = Duration::from_millis(1000);
    let mut last_tick = std::time::Instant::now();

    while app.running {
        terminal.draw(|f| ui::render(app, f))?;

        let timeout = tick_rate
            .saturating_sub(last_tick.elapsed());

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            if app.show_detail {
                                app.close_detail();
                            } else {
                                app.quit();
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if !app.show_detail {
                                app.next_process();
                            }
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if !app.show_detail {
                                app.prev_process();
                            }
                        }
                        KeyCode::Enter => app.toggle_detail(),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.refresh();
            last_tick = std::time::Instant::now();
        }
    }

    Ok(())
}
