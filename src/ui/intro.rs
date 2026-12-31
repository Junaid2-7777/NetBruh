//! A short, silent, cancellable introduction. One portrait and the window's
//! existing GDI back buffer are the only bitmaps needed for the sequence.
use super::paint::*;
use windows_sys::Win32::Graphics::Gdi::*;

pub(super) const DURATION: u32 = 1720;

// The ink gaps in the approved 1254 px portrait separate the three cutouts.
// Draw into those gaps to occlude each band without redrawing its contours.
const BANDS: [&[(i32, i32)]; 3] = [
    &[
        (618, 593),
        (652, 549),
        (732, 513),
        (817, 524),
        (874, 566),
        (907, 634),
        (804, 710),
        (795, 656),
        (707, 654),
        (670, 620),
        (622, 615),
    ],
    &[
        (481, 492),
        (547, 413),
        (654, 371),
        (742, 350),
        (860, 373),
        (956, 431),
        (1014, 525),
        (1030, 617),
        (1007, 687),
        (965, 630),
        (918, 566),
        (854, 523),
        (769, 506),
        (697, 514),
        (611, 544),
        (555, 506),
    ],
    &[
        (331, 382),
        (369, 313),
        (506, 226),
        (669, 170),
        (827, 167),
        (958, 204),
        (1062, 289),
        (1129, 397),
        (1153, 482),
        (1141, 552),
        (1070, 490),
        (969, 403),
        (863, 350),
        (746, 330),
        (641, 352),
        (530, 408),
        (409, 444),
        (399, 384),
    ],
];
const BEATS: [u32; 3] = [260, 596, 932];
const PRINT: Color = 0x080709;
const CHERRY: Color = 0xFF3026;

fn beat(ms: u32) -> u32 {
    [BEATS[0], BEATS[1], BEATS[2], 1470]
        .into_iter()
        .rev()
        .find(|t| ms >= *t)
        .unwrap_or(0)
}

// Hold identical frames between beats. The renderer reuses the backdrop.
pub(super) fn frame(ms: u32) -> u32 {
    ms.min(beat(ms) + 120)
}

impl Canvas {
    pub(super) unsafe fn intro(&self, dc: HDC, ms: u32) {
        let (w, h) = (self.width, self.height);
        let (cx, cy) = (w / 2, h / 2);
        self.fill(dc, [0, 0, w + 2, h + 2], YELLOW);
        // Corner registration marks and a diagonal ink pattern at the edges.
        for side in [-1, 1] {
            let edge = if side == 1 { w } else { 0 };
            let py = if side == 1 { 0 } else { h };
            for (offset, thickness) in [(0, 124), (138, 20), (172, 6)] {
                let x = edge - side * (offset + 51);
                let y = py + side * 448;
                self.points(
                    dc,
                    &[
                        (x, py),
                        (x - side * thickness, py),
                        (x + side * (224 - thickness), y),
                        (x + side * 224, y),
                    ],
                    PRINT,
                    0,
                );
            }
            for j in 0..25 {
                for i in 0..(30 - j) {
                    let x = edge - side * (i * 9 + 10);
                    let y = py + side * (222 + j * 9);
                    self.fill(dc, [x, y, 2, 2], 0xC9AF12);
                }
            }
            for (dist, dy, len, hh, color) in [
                (215, 92, 84, 5, PRINT),
                (189, 99, 156, 8, CHERRY),
                (112, 109, 145, 4, YELLOW),
                (118, 192, 105, 3, YELLOW),
                (98, 197, 126, 6, PRINT),
                (70, 201, 140, 3, CHERRY),
            ] {
                let x = edge - side * dist;
                self.fill(dc, [x.min(x + side * len), py + side * dy, len, hh], color);
            }
            for (a, b) in [(303, -160), (261, 78), (364, -16)] {
                self.mark(
                    dc,
                    cx + side * a - 7,
                    cy + side * b - 7,
                    14,
                    Mark::Plus,
                    INK,
                );
            }
        }
        let d = 394;
        let left = cx - d / 2;
        let top = cy - 271;
        let pos = |p: i32| (p * d + 627) / 1254;
        self.portrait(dc, left, top, d);
        for (band, beat) in BANDS.iter().zip(BEATS) {
            let elapsed = ms.saturating_sub(beat);
            if elapsed >= 114 {
                continue;
            }
            let min = band.iter().map(|p| p.0).min().unwrap();
            let max = band.iter().map(|p| p.0).max().unwrap();
            let cut = if elapsed == 0 {
                0
            } else {
                pos(min + (max - min) * elapsed as i32 / 114)
            };
            let old = SaveDC(dc);
            IntersectClipRect(
                dc,
                self.px(left + cut),
                self.px(top),
                self.px(left + d),
                self.px(top + d),
            );
            let mask: Vec<_> = band
                .iter()
                .map(|(x, y)| (left + pos(*x), top + pos(*y)))
                .collect();
            self.points(dc, &mask, PRINT, 0);
            RestoreDC(dc, old);
        }

        let flags = DT_CENTER | DT_SINGLELINE | DT_VCENTER;
        self.art(
            dc,
            &[
                Art::Text(
                    [cx - 280, cy + 124, 560, 94],
                    Font::Slant,
                    72,
                    INK,
                    "NETBRUH".into(),
                    flags,
                ),
                Art::Text(
                    [w - 202, h - 58, 172, 30],
                    Font::Code,
                    14,
                    INK,
                    "ESC   /   SKIP".into(),
                    DT_RIGHT | DT_SINGLELINE | DT_VCENTER,
                ),
            ],
        );
        for (i, beat) in BEATS.iter().enumerate() {
            let x = cx - 91 + 64 * i as i32;
            let y = cy + 234;
            self.points(
                dc,
                &[(x + 5, y), (x + 55, y), (x + 51, y + 10), (x, y + 10)],
                if ms < *beat {
                    0xD2B914
                } else if i == 2 {
                    CHERRY
                } else {
                    INK
                },
                0,
            );
        }
        // Brief displaced print slices on each beat, with no full-screen flash.
        let beat = beat(ms);
        let phase = (ms - beat) / 33;
        if phase < 3 {
            let sign = if phase == 1 { -1 } else { 1 };
            for (dy, thick, dx, span) in [(-173, 8, 16, 385), (-51, 5, -8, 420), (156, 10, 12, 514)]
            {
                let y = cy + dy + (beat % 47) as i32 / 3;
                let x = cx - span / 2;
                let shift = dx * sign / (phase + 1) as i32;
                BitBlt(
                    dc,
                    self.px(x + shift),
                    self.px(y),
                    self.px(span),
                    self.px(thick),
                    dc,
                    self.px(x),
                    self.px(y),
                    SRCCOPY,
                );
                self.fill(
                    dc,
                    [if shift < 0 { x + span - 36 } else { x }, y, 36, 3],
                    CHERRY,
                );
            }
        }
    }
}
