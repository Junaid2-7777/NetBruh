pub mod calendar;
pub mod probe;
pub mod storage;
pub mod wlan;

use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::{
    Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG},
    System::{
        RemoteDesktop::*, Threading::GetCurrentProcessId,
        WindowsProgramming::QueryUnbiasedInterruptTime,
    },
};

pub fn now() -> crate::model::Time {
    let mut raw = 0;
    unsafe {
        QueryUnbiasedInterruptTime(&mut raw);
    }
    crate::model::Time {
        awake: raw / 10_000_000,
        utc: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    }
}

pub fn wide(s: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(s.len() + 1);
    out.extend(s.encode_utf16());
    out.push(0);
    out
}

pub fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    let code = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            N as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    (code == 0).then_some(bytes)
}

pub fn console_owner() -> bool {
    unsafe {
        let mut session = 0;
        ProcessIdToSessionId(GetCurrentProcessId(), &mut session) != 0
            && session != 0
            && session == WTSGetActiveConsoleSessionId()
    }
}
