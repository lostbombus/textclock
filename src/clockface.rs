
use std::io;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind, KeyModifiers};
use color_eyre::{
    eyre::{bail, WrapErr},
    Result,
};
use ratatui::{
    buffer::Buffer,
    layout::{ Rect, Constraint, Layout },
    style::{Stylize, Style},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use tui_big_text::{BigText, PixelSize};

pub struct Clockface {
    hour: u8,
    minute: u8,
    second: u8,
    military: bool,
    meridiem: bool,
    show_secs: bool,
}

impl Clockface {
    

    pub fn time(&mut self, hour: u8, minute: u8, second: u8) {
        self.hour = hour;
        self.minute = minute;
        self.second = second;
    }

    fn content(&self) -> String {
        
        let (h,m,s) = (self.hour, self.minute, self.second);
        let meridiem = if self.meridiem {
            if h >= 12 {
                " pm"
            } else {
                " am"
            }
        } else { "" };
        let hm = if self.military {
            format!("{:02}:{:02}", h, m)
        } else {
            let hr = match h {
                0 => 12,
                n if n > 12 => n - 12,
                _ => h,
            };
            format!("{:2}:{:02}", hr, m)
        };

        let ss = if self.show_secs {
            format!(":{:02}", s)
        } else {
            format!("")
        };

        hm + &ss + meridiem
    }

    fn layout() -> Layout {
        let constraints = vec![
            Constraint::Percentage(100),
        ];
        Layout::horizontal(constraints)
    }

    fn areas(area: Rect) -> Rect {
        let areas = Self::layout().split(area);
        areas[0]
    }

}

impl Default for Clockface {
    fn default() -> Self {
        Self {
            hour: 0, minute: 0, second: 0, military: false,
            meridiem: true, show_secs: false
        }
    }
}

impl Widget for &Clockface {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let a = Clockface::areas(area);
        let big_text = BigText::builder()
            .centered()
            .pixel_size(PixelSize::Sextant)
            .style(Style::new().blue())
            .lines(vec![
                self.content().green().into(),
            ])
            .build();
        big_text.render(a, buf);
    }
}

