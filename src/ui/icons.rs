//! A process-private Lucide subset. The second code point is the Windows
//! Segoe MDL2 Assets fallback for machines that disallow private fonts.
use super::paint::{Canvas, Color, Font, Mark};
use std::ptr::null;
use windows_sys::Win32::{Foundation::HANDLE, Graphics::Gdi::*};

pub(super) unsafe fn load() -> HANDLE {
    const FONT: &[u8] = include_bytes!("../../assets/lucide.ttf");
    let mut count = 0u32;
    AddFontMemResourceEx(
        FONT.as_ptr().cast(),
        FONT.len() as u32,
        null(),
        &raw mut count,
    )
}

impl Mark {
    // The optional font exporter reads each corresponding upstream name.
    fn glyph(self) -> (u16, u16) {
        use Mark::*;
        match self {
            Close => (0xE1B2, 0xE711),             // x
            Min => (0xE11C, 0xE921),               // minus
            Cross => (0xE10E, 0xE7E8),             // log-out
            Plus => (0xE13D, 0xE710),              // plus
            Up => (0xE070, 0xE70E),                // chevron-up
            Down => (0xE06D, 0xE70D),              // chevron-down
            Forward => (0xE06F, 0xE76C),           // chevron-right
            Back => (0xE048, 0xE72B),              // arrow-left
            Edit => (0xE130, 0xE70F),              // pen-line
            Play => (0xE13C, 0xE768),              // play
            Pause => (0xE12E, 0xE769),             // pause
            Alert => (0xE193, 0xE7BA),             // triangle-alert
            Refresh => (0xE145, 0xE72C),           // refresh-cw
            Bars(0) => (0xE263, 0xE871),           // signal-zero
            Bars(1..=25) => (0xE261, 0xE86C),      // signal-low
            Bars(26..=50) => (0xE262, 0xE86D),     // signal-medium
            Bars(51..=75) => (0xE260, 0xE86F),     // signal-high
            Bars(_) => (0xE25F, 0xE870),           // signal
            Wifi => (0xE1AE, 0xE701),              // wifi
            Grip => (0xE0EB, 0xE76F),              // grip-vertical
            Search => (0xE151, 0xE721),            // search
            External => (0xE04D, 0xE8A7),          // arrow-up-right
            Copy => (0xE09E, 0xE8C8),              // copy
            Bin => (0xE18E, 0xE74D),               // trash-2
            Bolt => (0xE1B4, 0xE945),              // zap
            Overview => (0xE1C1, 0xE80F),          // layout-dashboard
            Queue => (0xE1D1, 0xE8FD),             // list-ordered
            Pulse => (0xE038, 0xE9D9),             // activity
            History => (0xE1F5, 0xE81C),           // history
            Checks => (0xE1FF, 0xEA18),            // shield-check
            Sliders => (0xE29A, 0xE9E9),           // sliders-horizontal
            Gear => (0xE154, 0xE713),              // settings
            Info => (0xE0F9, 0xE946),              // info
            Samples => (0xE529, 0xE8A9),           // layers
            Fullscreen(false) => (0xE112, 0xE740), // maximize
            Fullscreen(true) => (0xE11A, 0xE73F),  // minimize
        }
    }
}

impl Canvas {
    pub(super) unsafe fn mark(&self, dc: HDC, x: i32, y: i32, d: i32, m: Mark, color: Color) {
        // DT_NOCLIP permits a little overhang for font bearings.
        if RectVisible(dc, &self.rect([x - 3, y - 3, d + 6, d + 6])) == 0 {
            return;
        }
        let (lucide, system) = m.glyph();
        let old = SelectObject(dc, self.font(Font::Glyph, d));
        let glyph = if self.use_lucide() { lucide } else { system };
        SetTextColor(dc, self.color(color));
        DrawTextW(
            dc,
            &glyph,
            1,
            &mut self.rect([x, y, d, d]),
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP,
        );
        SelectObject(dc, old);
    }
}
