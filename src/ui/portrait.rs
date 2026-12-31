//! Decode only the embedded, fixed-size portrait produced by the artwork
//! exporter. No file I/O or OS image codec. There is one temporary DIB.
use super::{frame::Surface, paint::Canvas, *};

const SIZE: i32 = 480;
const _: () = assert!(SIZE * 3 % 4 == 0);
const DATA: &[u8] = include_bytes!("../../assets/portrait.rle");

// Run length in the high two bits, palette index in the low six. Blend
// translucent edges against the real background, including halftone dots.
fn composite(mut pixels: &mut [[u8; 3]]) -> Option<()> {
    let (palette, packed) = DATA.split_at_checked(64 * 4)?;
    let (size, packed) = packed.split_first_chunk::<4>()?;
    let count = u32::from_le_bytes(*size) as usize;
    let (dictionary, packed) = packed.split_at_checked(32 * 15)?;
    let (codes, extras) = packed.split_at_checked(count.div_ceil(2))?;
    let mut extras = extras.iter();
    let mut previous = 0u8;
    // Read one byte of the original run stream at a time. No intermediate
    // image, scratch dictionary or compressed-data allocation is needed.
    let mut runs = (0..count).map_while(|i| {
        let rank = (codes[i / 2] >> (4 * (i & 1))) & 15;
        previous = if rank == 15 {
            *extras.next()?
        } else {
            dictionary[usize::from(previous & 31) * 15 + usize::from(rank)]
        };
        Some(previous)
    });
    while let Some(tag) = runs.next() {
        let i = usize::from(tag & 63) * 4;
        let source: [u8; 4] = palette[i..i + 4].try_into().ok()?;
        let mut length = usize::from(tag >> 6) + 1;
        if length == 4 {
            length += usize::from(runs.next()?);
        }
        let (span, rest) = pixels.split_at_mut_checked(length)?;
        pixels = rest;
        match source[3] {
            0 => (),
            255 => span.fill([source[0], source[1], source[2]]),
            alpha => {
                let a = u16::from(alpha);
                for bg in span {
                    for channel in 0..3 {
                        bg[channel] =
                            ((source[channel] as u16 * a + bg[channel] as u16 * (255 - a) + 127)
                                / 255) as u8;
                    }
                }
            }
        }
    }
    pixels.is_empty().then_some(())
}

impl Canvas {
    pub(super) unsafe fn portrait(&self, dc: HDC, x: i32, y: i32, d: i32) {
        let (x, y, d) = (self.px(x), self.px(y), self.px(d));
        let format = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE,
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let dib = CreateDIBSection(dc, &format, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let Some(source) = Surface::with_bitmap(dc, dib) else {
            return;
        };
        if bits.is_null()
            || StretchBlt(source.dc, 0, 0, SIZE, SIZE, dc, x, y, d, d, SRCCOPY) == 0
            || GdiFlush() == 0
        {
            return;
        }
        // 24-bit top-down BGR. Alpha is already composited, so no spare
        // byte per pixel is needed. Each 1440-byte row is DWORD-aligned. The
        // owning Surface outlives this slice and GDI has finished writing.
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<[u8; 3]>(), (SIZE * SIZE) as usize);
        if composite(pixels).is_none() {
            return;
        }
        let saved = SaveDC(dc);
        SetStretchBltMode(dc, HALFTONE);
        SetBrushOrgEx(dc, 0, 0, null_mut());
        StretchBlt(dc, x, y, d, d, source.dc, 0, 0, SIZE, SIZE, SRCCOPY);
        RestoreDC(dc, saved);
    }
}
