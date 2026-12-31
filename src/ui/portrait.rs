//! Decode only the embedded, fixed-size portrait produced by the artwork
//! exporter. One indexed byte per pixel includes the background color.
use super::{
    frame::Surface,
    paint::{self, Canvas},
    *,
};

const SIDE: usize = 480;
const _: () = assert!(SIDE.is_multiple_of(4)); // A scan line must be DWORD aligned.
const DATA: &[u8] = include_bytes!("../../assets/portrait.rle");

// Run length in the high two bits, palette index in the low six. Blend
// translucent edges against the real background, including halftone dots.
fn composite(mut pixels: &mut [u8]) -> Option<()> {
    let (_, packed) = DATA.split_at_checked(64 * 4)?;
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
        let index = tag & 63;
        let mut length = usize::from(tag >> 6) + 1;
        if length == 4 {
            length += usize::from(runs.next()?);
        }
        let (span, rest) = pixels.split_at_mut_checked(length)?;
        pixels = rest;
        if index != 0 {
            for p in span {
                *p |= index;
            }
        }
    }
    pixels.is_empty().then_some(())
}

#[repr(C)]
struct Indexed {
    header: BITMAPINFOHEADER,
    colors: [[u32; 64]; 4],
}

fn header(w: i32, h: i32, bits: u16) -> BITMAPINFOHEADER {
    BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: bits,
        biCompression: BI_RGB,
        ..Default::default()
    }
}

// Only these inks occur beneath the portrait. Blend all 64 colors against
// each ink once. Two bits select the background and six select the color.
const INKS: [u32; 4] = [paint::YELLOW, paint::DOTS, paint::INK, paint::STREAK];

fn palette() -> Indexed {
    let mut format = Indexed {
        header: header(SIDE as i32, SIDE as i32, 8),
        colors: [[0; 64]; 4],
    };
    for (bank, ink) in format.colors.iter_mut().zip(INKS) {
        for (dst, color) in bank.iter_mut().zip(DATA.as_chunks::<4>().0) {
            let rgb = u32::from_le_bytes([color[0], color[1], color[2], 0]);
            *dst = paint::mix(ink, rgb, color[3]);
        }
    }
    format
}

// Sample the header at pixel centers. This avoids mixing yellow into
// dark dots on large displays. All reads are from our own memory tile.
fn background(pixels: &mut [u8], tile: &[u32], stride: usize, x: usize, y: usize, d: usize) {
    let offsets: [usize; SIDE] = std::array::from_fn(|i| (2 * i + 1) * d / (2 * SIDE));
    for (row, dy) in pixels.as_chunks_mut::<SIDE>().0.iter_mut().zip(&offsets) {
        let line = &tile[(y + dy) * stride + x..];
        for (dst, &dx) in row.iter_mut().zip(&offsets) {
            *dst = match line[dx] & 0xFFFFFF {
                paint::DOTS => 64,
                paint::INK => 128,
                paint::STREAK => 192,
                _ => 0,
            };
        }
    }
}

impl Canvas {
    pub(super) fn face_area(&self, w: i32, h: i32) -> [i32; 3] {
        if w == h {
            [0, 0, self.px(h)]
        } else {
            let d = h - 12;
            [self.px(w - d - 104), self.px(6), self.px(d)]
        }
    }

    pub(super) unsafe fn illustration_tile(&self, dc: HDC, w: i32, h: i32) -> Option<Surface> {
        let (width, height) = (self.px(w), self.px(h));
        let [x, y, d] = self.face_area(w, h);
        // A GDI-owned bitmap frees its pages at the end of the draw. A Vec
        // of this size can leave the process heap committed between paints.
        // Indexed has a BITMAPINFOHEADER followed by 256 RGBQUAD entries.
        let format = palette();
        let mut indices = null_mut();
        let dib = CreateDIBSection(
            dc,
            (&raw const format).cast(),
            DIB_RGB_COLORS,
            &mut indices,
            null_mut(),
            0,
        );
        let source = Surface::with_bitmap(dc, dib)?;
        if indices.is_null() {
            return None;
        }
        // A 480 px, 8 bpp scan line needs no padding. Initialize the
        // entire index plane before reading and combining background bits.
        indices.cast::<u8>().write_bytes(0, SIDE * SIDE);
        let pixels = std::slice::from_raw_parts_mut(indices.cast::<u8>(), SIDE * SIDE);
        let tile = if w == h {
            // The intro has a flat yellow backdrop (bank zero).
            Surface::new(dc, width, height)?
        } else {
            let format = BITMAPINFO {
                bmiHeader: header(width, height, 32),
                ..Default::default()
            };
            let mut bits = null_mut();
            let dib = CreateDIBSection(dc, &format, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let tile = Surface::with_bitmap(dc, dib)?;
            self.fill(tile.dc, [0, 0, w, h], paint::YELLOW);
            self.print_header(tile.dc, w, h);
            if bits.is_null() || GdiFlush() == 0 {
                return None;
            }
            // The owned, top-down 32-bit DIB has exactly width words per row.
            // Finish this read before GDI resumes drawing into it.
            let bg =
                std::slice::from_raw_parts(bits.cast::<u32>(), width as usize * height as usize);
            background(
                pixels,
                bg,
                width as usize,
                x as usize,
                y as usize,
                d as usize,
            );
            tile
        };
        composite(pixels)?;
        SetStretchBltMode(tile.dc, HALFTONE);
        SetBrushOrgEx(tile.dc, 0, 0, null_mut());
        (StretchBlt(
            tile.dc,
            x,
            y,
            d,
            d,
            source.dc,
            0,
            0,
            SIDE as i32,
            SIDE as i32,
            SRCCOPY,
        ) != 0)
            .then_some(tile)
    }
}
