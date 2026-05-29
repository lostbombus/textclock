

use chrono::{DateTime, TimeZone, Utc, Local, Timelike, Datelike, Weekday};

#[derive(Clone, Copy)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
    pub second: u8
}

impl Default for Time {
    fn default() -> Self {
        Self { hour: 0, minute: 0, second: 0 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Date {
    pub weekday: u8,
    pub day_of_month: u8,
    pub month: u8,
    pub year: u16,
}


pub struct Clock {
    last_time: Time,
    last_date: Date,
}


impl Clock {



    pub fn new() -> Self {
        Self {
            last_time: Time::default(),
            last_date: Date::default()
        }
    }

    pub fn time(&self) -> Time {
        self.last_time
    }

    pub fn date(&self) -> Date {
       self.last_date
    }


    pub fn update_time(&mut self) {
        let now = Local::now();
        self.last_time.hour = now.hour() as u8;
        self.last_time.minute = now.minute() as u8;
        self.last_time.second = now.second() as u8;
    }

    pub fn update_date(&mut self) {
        let now = Local::now();
        self.last_date = Date {
            weekday: now.weekday() as u8,
            day_of_month: now.day() as u8,
            month: now.month() as u8,
            year: now.year() as u16,
        }
    }

    
}

