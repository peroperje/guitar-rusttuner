mod audio;
mod tuner;
mod ui;
use std::{io, sync::mpsc, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

use crate::{tuner::TunerReading, ui::TunerWidget};
use tui_big_text::{BigText, PixelSize};

#[derive(Debug, Default)]
pub struct App {
    reading: TunerReading,
    exit: bool,
}

impl App {
    /// runs the application's main loop until the user quits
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

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Guitar Tuner in Rust ".bold());
        let instructions = Line::from(vec![" Quit ".into(), "<Q> ".blue().bold()]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK)
            .padding(Padding::top(0));

        let inner = block.inner(area);
        block.render(area, buf);
        let number_area = inner.centered_vertically(Constraint::Length(8));
        let combined_line = Line::from(vec![
            Span::styled("E: ", Color::LightBlue),
            Span::styled(self.counter.to_string(), Color::White),
        ]);
        let tone_text = BigText::builder()
            .pixel_size(PixelSize::Full)
            .style(Style::new().fg(Color::LightBlue))
            .lines(vec![combined_line])
            .centered()
            .build();
        tone_text.render(number_area, buf);
    }
}

fn main() -> io::Result<()> {
    //ratatui::run(|terminal| App::default().run(terminal))
    let (tx, rx) = mpsc::channel();
    audio::start_audio_thread(tx);

    ratatui::run(|terminal| App::default().run(terminal, rx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.area, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━ Guitar Tuner in Rust ━━━━━━━━━━━━━┓",
            "┃                    Value: 0                    ┃",
            "┃                                                ┃",
            "┗━ Decrement <Left> Increment <Right> Quit <Q> ━━┛",
        ]);
        let title_style = Style::new().bold();
        let counter_style = Style::new().yellow();
        let key_style = Style::new().blue().bold();
        expected.set_style(Rect::new(14, 0, 22, 1), title_style);
        expected.set_style(Rect::new(28, 1, 1, 1), counter_style);
        expected.set_style(Rect::new(13, 3, 6, 1), key_style);
        expected.set_style(Rect::new(30, 3, 7, 1), key_style);
        expected.set_style(Rect::new(43, 3, 4, 1), key_style);

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_event() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Right.into());
        assert_eq!(app.counter, 1);

        app.handle_key_event(KeyCode::Left.into());
        assert_eq!(app.counter, 0);

        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }
}
