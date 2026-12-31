//! Window preferences are independent of the encrypted recovery policy.
//! The offline preview only keeps a copy in memory for its own session.
use crate::win::storage::Store;
use std::{fs::File, io::Read};

const FILE: &str = "window.cfg";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum UiSize {
    Small,
    #[default]
    Normal,
    Large,
}

impl UiSize {
    pub(super) fn scale(self) -> f64 {
        match self {
            Self::Small => 0.70,
            Self::Normal => 0.875,
            Self::Large => 1.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Preferences {
    pub size: UiSize,
    pub exit_on_close: bool,
}

impl Preferences {
    pub(super) fn load() -> Option<Self> {
        let mut file = File::open(Store::open().ok()?.root().join(FILE)).ok()?;
        let mut buf = [0; 2];
        file.read_exact(&mut buf).ok()?;
        let size = match buf[0] {
            b'S' => UiSize::Small,
            b'N' => UiSize::Normal,
            b'L' => UiSize::Large,
            _ => return None,
        };
        Some(Self {
            size,
            exit_on_close: buf[1] == b'1',
        })
    }

    pub(super) fn save(self) -> Result<(), ()> {
        let size = match self.size {
            UiSize::Small => b'S',
            UiSize::Normal => b'N',
            UiSize::Large => b'L',
        };
        Store::open()?.write_atomic(FILE, &[size, b'0' + u8::from(self.exit_on_close)])
    }
}
