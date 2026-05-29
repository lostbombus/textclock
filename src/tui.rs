use std::io;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::event::{self, Event as CrosstermEvent, KeyCode, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind, KeyModifiers};
use color_eyre::{
    eyre::{bail, WrapErr},
    Result,
};
use ratatui::{
    buffer::Buffer,
    layout::{ Rect, Constraint, Layout, Margin },
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};

use crate::event::{Event, EventHandler};
use crate::clock::{Time, Clock};
use crate::clockface::Clockface;
use crate::dateinfo::DateInfo;


pub struct Tui {
    events: EventHandler,
    clock: Clock,
    time_update: bool,
    clockface: Clockface,
    dateinfo: DateInfo,
    exit: bool,
}

impl Tui {

    pub fn new() -> Self {
        Self {
            events: EventHandler::new(250),
            clock: Clock::new(),
            clockface: Clockface::default(),
            dateinfo: DateInfo::default(),
            exit: false,
            time_update: true,
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| {
                self.draw(frame)
            })?;
            self.handle_events().wrap_err("handle events failed")?;
            if self.time_update {
                self.update_clockface();
                self.update_dateinfo();
            }
        }
        Ok(())
    }

    fn layout() -> Layout {
        let constraints = vec![
            Constraint::Length(6),
            Constraint::Length(6)
        ];
        Layout::vertical(constraints)
    }

    fn clockface_area(area: Rect) -> Rect {
        Self::layout().split(area)[0]
    }

    fn dateinfo_area(area: Rect) -> Rect {
        Self::layout().split(area)[1]
    }

    pub fn draw(&self, frame: &mut Frame) {
        let clock_area = frame.area().inner(Margin::new(0, 3));
        frame.render_widget(&self.clockface, Self::clockface_area(clock_area));
        frame.render_widget(&self.dateinfo, Self::dateinfo_area(clock_area));
    }


    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {},
        }
    }

    fn handle_events(&mut self) -> Result<()> {
        match self.events.next()? {
            Event::Key(e) => self.handle_key_event(e),
            Event::Tick => {},
            _ => {},
        }
        Ok(())
    }

    fn update_clockface(&mut self) {
        self.clock.update_time();
        let now = self.clock.time();
        self.clockface.time(now.hour, now.minute, now.second);
    }

    fn update_dateinfo(&mut self) {
        self.clock.update_date();
        let today = self.clock.date();
        self.dateinfo.date(today);
    }


}

pub fn run() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let tui_result = Tui::new().run(&mut terminal);
    ratatui::restore();
    tui_result
}

