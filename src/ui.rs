use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Color, Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Padding, Widget},
};
use tui_big_text::{BigText, PixelSize};

use crate::tuner::TunerReading;

pub struct TunerWidget<'a> {
    pub reading: &'a TunerReading,
}

impl Widget for TunerWidget<'_> {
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

        // Određivanje boje: zeleno ako je unutar ±3 centa
        let is_in_tune = self.reading.is_active && self.reading.diff.abs() <= 3;
        let status_color = if !self.reading.is_active {
            Color::DarkGray
        } else if is_in_tune {
            Color::Green
        } else {
            Color::Yellow
        };

        // Formatiranje razlike sa predznakom (+ ili -)
        let diff_text = if !self.reading.is_active {
            "--".to_string()
        } else if self.reading.diff > 0 {
            format!("+{}", self.reading.diff)
        } else {
            self.reading.diff.to_string()
        };

        let combined_line = Line::from(vec![
            Span::styled(format!("{}: ", self.reading.note_name), status_color),
            Span::styled(diff_text, Color::White),
        ]);

        let tone_text = BigText::builder()
            .pixel_size(PixelSize::Full)
            .style(Style::new().fg(status_color))
            .lines(vec![combined_line])
            .centered()
            .build();

        tone_text.render(number_area, buf);
    }
}
