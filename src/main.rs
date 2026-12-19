mod app;
mod router;
mod theme;
mod ui;

use app::App;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = App {
            theme: theme::Theme::load(),
            ..App::default()
        };
        while !app.quit {
            terminal.draw(|frame| ui::draw(frame, &app))?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.on_key(key.code, key.modifiers);
            }
        }
        Ok(())
    })
}
