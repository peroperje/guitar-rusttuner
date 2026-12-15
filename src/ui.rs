use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Widget},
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
            .padding(Padding::uniform(1));

        let inner = block.inner(area);
        block.render(area, buf);
        //Start New code
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(8), // 1. BigText (Nota i diff)
                Constraint::Length(3), // 2. Vizuelna igla
                Constraint::Min(2),    // 3. Prosečna vrednost (AVG)
            ])
            .split(inner);
        let live_int = self.reading.live_diff.round() as i32;
        let is_in_tune = self.reading.is_active && live_int.abs() <= 3;
        let status_color = if !self.reading.is_active {
            Color::DarkGray
        } else if is_in_tune {
            Color::Green
        } else {
            Color::Yellow
        };
        // 1. GORNJI DEO: BigText
        let diff_text = if !self.reading.is_active {
            "--".to_string()
        } else if live_int > 0 {
            format!("+{}", live_int)
        } else {
            live_int.to_string()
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
        tone_text.render(chunks[0], buf);
        // 2. SREDNJI DEO: Klizač / Igla (-50c do +50c)
        let (slider_cents, show_needle, slider_color) = if self.reading.is_active {
            (self.reading.live_diff, true, status_color)
        } else if let Some((_, avg_cents)) = self.reading.last_avg {
            let avg_color = if avg_cents.round().abs() <= 3.0 {
                Color::Green
            } else {
                Color::Cyan
            };
            (avg_cents, true, avg_color)
        } else {
            (0.0, false, Color::DarkGray)
        };

        let needle_line = build_needle_slider(
            slider_cents,
            show_needle,
            slider_color,
            chunks[1].width as usize,
        );
        Paragraph::new(needle_line)
            .alignment(Alignment::Center)
            .render(chunks[1], buf);
        // 3. DONJI DEO: Prosek prethodnog okidanja (AVG)
        let avg_line = match &self.reading.last_avg {
            Some((note, avg_diff)) => {
                let avg_int = avg_diff.round() as i32;
                let avg_color = if avg_int.abs() <= 3 {
                    Color::Green
                } else {
                    Color::Cyan
                };
                let formatted_avg = if avg_int > 0 {
                    format!("+{}", avg_int)
                } else {
                    avg_int.to_string()
                };

                Line::from(vec![
                    //   Span::styled("Last Avg: ", Style::default().fg(Color::Gray)),
                    Span::styled(
                        format!("{} ({} cents)", note, formatted_avg),
                        Style::default().fg(avg_color).add_modifier(Modifier::BOLD),
                    ),
                ])
            }
            None => Line::from(Span::styled(
                "Recording...",
                Style::default().fg(Color::DarkGray),
            )),
        };

        Paragraph::new(avg_line)
            .alignment(Alignment::Center)
            .render(chunks[2], buf);

        fn build_needle_slider(
            cents: f32,
            active: bool,
            color: Color,
            max_width: usize,
        ) -> Line<'static> {
            // Ograničavamo širinu klizača na max 51 karakter (neparan broj da bi centar bio tačno na sredini)
            let width = max_width.saturating_sub(4).min(51);
            let width = if width % 2 == 0 {
                width.saturating_sub(1)
            } else {
                width
            };
            if width < 11 {
                return Line::from("");
            }

            let center = width / 2;
            let clamped = cents.clamp(-50.0, 50.0);
            let needle_pos = (((clamped + 50.0) / 100.0) * (width - 1) as f32).round() as usize;

            let mut spans = Vec::with_capacity(width + 2);
            spans.push(Span::styled("♭ ", Style::default().fg(Color::DarkGray)));

            for i in 0..width {
                if active && i == needle_pos {
                    // Pokretna igla
                    spans.push(Span::styled(
                        "◆",
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ));
                } else if i == center {
                    // Fiksni centar (0 centi)
                    spans.push(Span::styled("┃", Style::default().fg(Color::White)));
                } else {
                    spans.push(Span::styled("─", Style::default().fg(Color::DarkGray)));
                }
            }

            spans.push(Span::styled(" ♯", Style::default().fg(Color::DarkGray)));
            Line::from(spans)
        }
        // End new code
    }
}
