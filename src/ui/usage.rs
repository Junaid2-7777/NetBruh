//! Process counters for the visible sidebar. No service, polling thread,
//! per-frame queries or working-set manipulation.
use super::*;
use paint::{Bounds, Font, DIM, LINE, TEXT, YELLOW};
use windows_sys::Win32::System::{ProcessStatus::*, SystemInformation::*};

const INTERVAL: u32 = 2000;
// Measurements are thousandths of a percent. Only the meter fill is capped.
const CPU_FULL: u32 = 2_000;
const RAM_FULL: u32 = 1_000;
const SLASHES: i32 = 10;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Reading {
    cpu: Option<u32>,
    ram: Option<u32>,
}

// Percentages, including both spoken values, fit in short fixed buffers.
// A meter tick should never have to allocate a formatted String.
struct Percent(Option<u32>);

impl std::fmt::Display for Percent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            None => f.write_str("—"),
            Some(0) => f.write_str("0.00%"),
            Some(n) if n < 100 => write!(f, "0.{n:03}%"),
            Some(n) => write!(f, "{}.{:02}%", n / 1000, n % 1000 / 10),
        }
    }
}

fn formatted<'a>(buf: &'a mut [u8], args: std::fmt::Arguments<'_>) -> &'a str {
    use std::io::Write;
    let mut rest = &mut *buf;
    if rest.write_fmt(args).is_err() {
        return "—";
    }
    let left = rest.len();
    std::str::from_utf8(&buf[..buf.len() - left]).unwrap_or("—")
}

impl Reading {
    pub(super) fn label(self, buf: &mut [u8; 96]) -> &str {
        formatted(
            buf,
            format_args!(
                "NetBruh CPU {}, RAM usage {}. Full scale is 2% for CPU and 1% for RAM.",
                Percent(self.cpu),
                Percent(self.ram)
            ),
        )
    }
}

fn percentage(used: f64, total: f64) -> Option<u32> {
    if total <= 0.0 {
        return None;
    }
    // Retain only the precision that actually appears on screen.
    let n = (used * 100_000.0 / total).round().min(100_000.0) as u32;
    Some(if n < 100 { n } else { (n + 5) / 10 * 10 })
}

#[derive(Default)]
pub(super) struct Monitor {
    timer: bool,
    last: Option<(Instant, u64)>,
    cores: u32,
    memory: u64,
    current: Reading,
}

unsafe fn ticks() -> Option<u64> {
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let ok = GetProcessTimes(
        GetCurrentProcess(),
        &mut created,
        &mut exited,
        &mut kernel,
        &mut user,
    );
    let time = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    (ok != 0).then(|| time(kernel) + time(user))
}

unsafe fn resident_bytes() -> Option<usize> {
    // Private resident bytes on current Windows. Older builds only expose the
    // full working set, which also includes shared DLL and mapped-file pages.
    let mut counters = PROCESS_MEMORY_COUNTERS_EX2::default();
    let size = size_of_val(&counters) as u32;
    if K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut counters).cast(), size) != 0 {
        if counters.PrivateWorkingSetSize != 0 {
            return Some(counters.PrivateWorkingSetSize);
        }
        if counters.WorkingSetSize != 0 {
            return Some(counters.WorkingSetSize);
        }
    }
    let mut basic = PROCESS_MEMORY_COUNTERS::default();
    (K32GetProcessMemoryInfo(GetCurrentProcess(), &mut basic, size_of_val(&basic) as u32) != 0)
        .then_some(basic.WorkingSetSize)
}

impl Monitor {
    pub(super) unsafe fn start(&mut self, window: HWND, canvas: &Canvas) {
        if !self.timer {
            self.cores = GetActiveProcessorCount(ALL_PROCESSOR_GROUPS).max(1);
            let mut memory = MEMORYSTATUSEX {
                dwLength: size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            GlobalMemoryStatusEx(&mut memory);
            self.memory = memory.ullTotalPhys;
            self.sample();
            self.timer = SetCoalescableTimer(window, USAGE_TIMER, INTERVAL, None, 250) != 0;
        }
        canvas.usage.set(self.current);
    }

    pub(super) unsafe fn stop(&mut self, window: HWND) {
        KillTimer(window, USAGE_TIMER);
        *self = Self::default();
    }

    unsafe fn sample(&mut self) {
        let now = Instant::now();
        let work = ticks();
        let cpu = work.zip(self.last).and_then(|(total, (then, prev))| {
            // FILETIME counts 100 ns across threads. Divide by machine capacity.
            let work = total.checked_sub(prev)? as f64;
            let capacity =
                now.duration_since(then).as_secs_f64() * 10_000_000.0 * f64::from(self.cores);
            percentage(work, capacity)
        });
        self.last = work.map(|ticks| (now, ticks));
        let ram = resident_bytes().and_then(|bytes| percentage(bytes as f64, self.memory as f64));
        self.current = Reading { cpu, ram };
    }
}

impl<D: Driver> App<D> {
    pub(super) unsafe fn update_usage(&mut self) {
        if !self.usage.timer || IsIconic(self.h) != 0 || IsWindowVisible(self.h) == 0 {
            return;
        }
        self.usage.sample();
        let reading = self.usage.current;
        if self.canvas.usage.replace(reading) == reading || self.intro.is_some() {
            return;
        }
        // Keep ongoing edits, dragging, and animations independent of sampling.
        for &(index, label) in &self.labels {
            if let Some(Art::Meters(bounds)) = self.scene.base.art.get(index) {
                SetWindowTextW(
                    label,
                    paint::terminated(reading.label(&mut [0; 96]), &mut [0; 257]).as_ptr(),
                );
                if self.motion.is_none() {
                    InvalidateRect(self.h, &self.canvas.rect(*bounds), 0);
                }
                break;
            }
        }
    }
}

impl Canvas {
    pub(super) unsafe fn meters(&self, dc: HDC, [x, y, w, _]: Bounds) {
        let reading = self.usage.get();
        let extended = w >= 194;
        let pad = (w - 190).max(0) / 2;
        for (i, (name, n, full)) in [
            ("CPU:", reading.cpu, CPU_FULL),
            ("RAM usage:", reading.ram, RAM_FULL),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y + 23 * i as i32;
            let text = |s: &str, r: Bounds, font: Font, size: i32, color, align| {
                let old = SelectObject(dc, self.font(font, size));
                SetTextColor(dc, self.color(color));
                DrawTextW(
                    dc,
                    paint::terminated(s, &mut [0; 257]).as_ptr(),
                    -1,
                    &mut self.rect(r),
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | align,
                );
                SelectObject(dc, old);
            };
            if extended {
                text(
                    name,
                    [x + pad + 3, top, 70, 22],
                    Font::Normal,
                    12,
                    DIM,
                    DT_LEFT,
                );
                text(
                    formatted(&mut [0; 12], format_args!("{}", Percent(n))),
                    [x + pad + 69, top, 53, 22],
                    Font::Mono,
                    13,
                    TEXT,
                    DT_RIGHT,
                );
            } else {
                text(
                    if i == 0 { "CPU" } else { "RAM" },
                    [x + 1, top, w - 2, 13],
                    Font::Code,
                    11,
                    DIM,
                    DT_CENTER,
                );
            }
            let level = n.unwrap_or(0).min(full) as i32;
            let step_value = full as i32 / SLASHES;
            let (left, base, step, high) = if extended {
                (x + pad + 132, top + 16, 6, 10)
            } else {
                (x + (w - 50) / 2, top + 20, 5, 6)
            };
            for bar in 0..SLASHES {
                let a = left + bar * step;
                let lean = if extended { 5 } else { 3 };
                self.points(dc, &[(a, base), (a + lean, base - high)], LINE, 2);
                let fill = level - bar * step_value;
                if fill > 0 {
                    let height = if fill >= step_value {
                        high
                    } else {
                        ((high * fill + step_value / 2) / step_value).clamp(1, high - 1)
                    };
                    let dx = (lean * height + high / 2) / high;
                    self.points(dc, &[(a, base), (a + dx, base - height)], YELLOW, 2);
                }
            }
        }
    }
}
