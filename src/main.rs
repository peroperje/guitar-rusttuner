mod audio;
mod tuner;
mod ui;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};
use std::{io, sync::mpsc, time::Duration};

use crate::{tuner::TunerReading, ui::TunerWidget};

#[derive(Debug, Default)]
pub struct App {
    reading: TunerReading,
    exit: bool,
}

impl App {
    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        rx: mpsc::Receiver<TunerReading>,
    ) -> io::Result<()> {
        while !self.exit {
            // Uzmi sve pristigle podatke sa mikrofona bez blokiranja UI-a
            while let Ok(new_reading) = rx.try_recv() {
                self.reading = new_reading;
            }

            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let widget = TunerWidget {
            reading: &self.reading,
        };
        frame.render_widget(widget, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        // event::poll sprečava da UI stoji i čeka taster dok se svira gitara
        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == KeyEventKind::Press {
                    self.handle_key_event(key_event);
                }
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.code == KeyCode::Char('q') {
            self.exit = true;
        }
    }
}

fn main() -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    audio::start_audio_thread(tx);

    ratatui::run(|terminal| App::default().run(terminal, rx))
}
