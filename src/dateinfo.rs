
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

use crate::clock::Date;

pub struct DateInfo {
    weekday: &'static str,
    month: &'static str,
    day: u8,
    year: u16
}

impl DateInfo {
    
    pub fn date(&mut self, date: Date) {
        self.weekday = match date.weekday {
            0 => "Monday", 1 => "Tuesday", 2 => "Wednesday", 3 => "Thursday",
            4 => "Friday", 5 => "Saturday", 6 => "Sunday", _ => unimplemented!()
        };
        self.month = match date.month {
            1 => "January", 2 => "February", 3 => "March", 4 => "April",
            5 => "May", 6 => "June", 7 => "July", 8 => "August",
            9 => "September", 10 => "October", 11 => "November", 12 => "December",
            _ => unimplemented!()
        };
        self.day = date.day_of_month;
        self.year = date.year;
    }

    fn content(&self) -> String {
        let (wd, m, md, y) =
            (self.weekday, self.month, self.day, self.year);
        format!("{}, {} {}, {}", wd, md, m, y)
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

impl Default for DateInfo {
    fn default() -> Self {
        Self {
            weekday: "", month: "", day: 0, year: 0
        }
    }
}

impl Widget for &DateInfo {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let a = DateInfo::areas(area);
        let big_text = BigText::builder()
            .centered()
            .pixel_size(PixelSize::Octant)
            .style(Style::new().blue())
            .lines(vec![
                self.content().blue().into(),
            ])
            .build();
        big_text.render(a, buf);
    }
}

