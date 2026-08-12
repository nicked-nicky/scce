//! Interactive CLI — a thin TUI for building and running SCCE command
//! chains without memorizing the compact glyph syntax by hand.
//!
//! Flow: pick a command -> pick a location (if the command has any) -> add
//! flags (with optional values) -> add arguments -> land on the chain
//! review screen, where the chain can grow, be edited, or be executed.

mod app;
mod ui;

use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{context::EngineContext, engine::ScceEngine};

pub use app::App;

/// Launches the interactive builder, taking over the terminal until the
/// user quits. Terminal state is always restored on the way out, even if
/// the event loop returns an error.
pub fn run(engine: &ScceEngine, ctx: &EngineContext) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(&engine.commands);
    let result = event_loop(&mut terminal, &mut app, engine, ctx);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn event_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    engine: &ScceEngine,
    ctx: &EngineContext,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, &*app))?;

        // Poll with a timeout instead of blocking so the UI stays
        // responsive even if we later add background/async work.
        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                // On Windows, crossterm reports key-release/repeat events
                // too; only act on presses to avoid double-handling input.
                if key.kind == KeyEventKind::Press {
                    app.on_key(engine, ctx, key.code);
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
