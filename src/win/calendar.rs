//! Resolve the Windows local date at the instant an event occurred, including
//! daylight saving transitions. Recovery timers continue to use UTC/awake time.
use std::{fmt, ptr::null};
use windows_sys::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTimeEx},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Date {
    year: u16,
    month: u16,
    day: u16,
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub struct Local {
    pub date: Date,
    hour: u16,
    minute: u16,
}

impl Local {
    pub fn clock(&self) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| write!(f, "{:02}:{:02}", self.hour, self.minute))
    }
    pub fn short(&self) -> impl fmt::Display + '_ {
        fmt::from_fn(move |f| {
            write!(
                f,
                "{:02}-{:02} {}",
                self.date.month,
                self.date.day,
                self.clock()
            )
        })
    }
}

pub fn local(utc: u64) -> Option<Local> {
    let ticks = utc.checked_add(11_644_473_600)?.checked_mul(10_000_000)?;
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut source = SYSTEMTIME::default();
    let mut at = SYSTEMTIME::default();
    unsafe {
        if FileTimeToSystemTime(&ft, &mut source) == 0
            || SystemTimeToTzSpecificLocalTimeEx(null(), &source, &mut at) == 0
            || at.wYear > 9999
        {
            return None;
        }
    }
    Some(Local {
        date: Date {
            year: at.wYear,
            month: at.wMonth,
            day: at.wDay,
        },
        hour: at.wHour,
        minute: at.wMinute,
    })
}
