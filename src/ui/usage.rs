//! Process counters for the visible sidebar. No service, polling thread,
//! per-frame queries or working-set manipulation.
use super::*;
use paint::{Bounds, Font, DIM, LINE, TEXT, YELLOW};
use windows_sys::Win32::System::{ProcessStatus::*, SystemInformation::*};

const INTERVAL: u32 = 1500;
const FULL: u32 = 1000; // one percent, measured in thousandths of a percent

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Reading {
    cpu: Option<u32>,
    ram: Option<u32>,
}

fn percent(n: Option<u32>) -> String {
    match n {
        None => "—".into(),
        Some(0) => "0.00%".into(),
        Some(n) if n < 100 => format!("0.{n:03}%"),
        Some(n) => {
            let hundredths = (n + 5) / 10;
            format!("{}.{:02}%", hundredths / 100, hundredths % 100)
        }
    }
}

impl Reading {
    pub(super) fn label(self) -> String {
        format!(
            "NetBruh CPU {}, RAM usage {}. Full scale is one percent.",
            percent(self.cpu),
            percent(self.ram)
        )
    }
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
            self.timer = SetTimer(window, USAGE_TIMER, INTERVAL, None) != 0;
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
            let elapsed = now.duration_since(then).as_nanos();
            if elapsed == 0 {
                return None;
            }
            // FILETIME counts 100 ns, summed over all threads. Normalize by
            // total machine capacity, so one busy core is 1 / cores.
            let capacity = elapsed * u128::from(self.cores);
            let busy = u128::from(total.checked_sub(prev)?) * 100;
            Some(((busy * 100_000 + capacity / 2) / capacity).min(100_000) as u32)
        });
        self.last = work.map(|ticks| (now, ticks));
        let ram = resident_bytes().and_then(|bytes| {
            let total = u128::from(self.memory);
            ((bytes as u128 * 100_000 + total / 2).checked_div(total)).map(|n| n as u32)
        });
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
                SetWindowTextW(label, wide(&reading.label()).as_ptr());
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
        for (i, (name, n)) in [("CPU", reading.cpu), ("RAM usage", reading.ram)]
            .into_iter()
            .enumerate()
        {
            let top = y + 23 * i as i32;
            let text = |s: &str, r: Bounds, font: Font, size: i32, color, align| {
                let old = SelectObject(dc, self.font(font, size));
                SetTextColor(dc, self.color(color));
                DrawTextW(
                    dc,
                    wide(s).as_ptr(),
                    -1,
                    &mut self.rect(r),
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | align,
                );
                SelectObject(dc, old);
            };
            if extended {
                text(
                    &format!("{name}:"),
                    [x + pad + 3, top, 70, 22],
                    Font::Normal,
                    12,
                    DIM,
                    DT_LEFT,
                );
                text(
                    &percent(n),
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
            let bars = n.unwrap_or(0).min(FULL);
            let (left, base, step, high) = if extended {
                (x + pad + 132, top + 16, 6, 10)
            } else {
                (x + (w - 50) / 2, top + 20, 5, 6)
            };
            for bar in 0..10 {
                let a = left + bar * step;
                let lean = if extended { 5 } else { 3 };
                self.points(dc, &[(a, base), (a + lean, base - high)], LINE, 2);
                let fill = bars.saturating_sub(bar as u32 * 100).min(100) as i32;
                if fill > 0 {
                    let height = ((high * fill + 50) / 100).max(1);
                    let dx = (lean * height + high / 2) / high;
                    self.points(dc, &[(a, base), (a + dx, base - height)], YELLOW, 2);
                }
            }
        }
    }
}
