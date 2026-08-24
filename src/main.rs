mod ui;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io::{self, stdout},
    time::{Duration, Instant},
};
use crate::ui::App;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new().await?;

    // ===== SPLASH SCREEN =====
    let splash_start = Instant::now();
    while splash_start.elapsed() < Duration::from_millis(2200) {
        terminal.draw(|f| ui::draw_splash(f))?;
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(_) = event::read()? {
                break; // Skip splash with any key
            }
        }
    }

    // ===== MAIN LOOP =====
    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();

    let result = run_app(&mut terminal, &mut app, tick_rate, &mut last_tick).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {e:?}");
    }
    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    tick_rate: Duration,
    last_tick: &mut Instant,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('/') => app.start_search(),
                    KeyCode::Char(' ') => app.toggle_play_pause(),
                    KeyCode::Char('n') | KeyCode::Right => app.next_track(),
                    KeyCode::Char('p') | KeyCode::Left => app.prev_track(),
                    KeyCode::Char('l') => app.toggle_like(),
                    KeyCode::Down | KeyCode::Char('j') => app.select_next(),
                    KeyCode::Up | KeyCode::Char('k') => app.select_prev(),
                    KeyCode::Enter => app.activate_selected(),
                    KeyCode::Tab => app.next_panel(),
                    KeyCode::BackTab => app.prev_panel(),
                    _ => {}
                },
                Event::Mouse(mouse) => app.handle_mouse(mouse),
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.on_tick().await;
            *last_tick = Instant::now();
        }
    }
}
