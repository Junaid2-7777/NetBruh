//! One bounded DPAPI envelope. The stop sentinel is independent so a failed
//! atomic replace cannot silently resurrect an earlier armed configuration.
use crate::book::Book;
use bincode::Options;
use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{Read, Write},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Security::Cryptography::*,
        Storage::FileSystem::*,
        System::{Com::CoTaskMemFree, Registry::*},
        UI::Shell::*,
    },
};

const LIMIT: u64 = 256 * 1024;
const MAGIC: &[u8] = b"NETBRUH\x01";
pub struct Store(PathBuf);

fn utf16(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain([0]).collect()
}

// Borrow the output of DPAPI directly for serialization or file I/O.
// A single owner clears and frees the Windows allocation on all exits.
struct ProtectedBuffer(CRYPT_INTEGER_BLOB);

impl ProtectedBuffer {
    fn bytes(&self) -> &[u8] {
        // protect() accepts only successful calls with non-null storage.
        unsafe { std::slice::from_raw_parts(self.0.pbData, self.0.cbData as usize) }
    }
}
impl Drop for ProtectedBuffer {
    fn drop(&mut self) {
        unsafe {
            self.0.pbData.write_bytes(0, self.0.cbData as usize);
            LocalFree(self.0.pbData.cast());
        }
    }
}

fn protect(src: &mut [u8], seal: bool) -> Result<ProtectedBuffer, ()> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: src.len() as u32,
        pbData: src.as_mut_ptr(),
    };
    let mut result = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let ok = if seal {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut result,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut result,
            )
        };
        if ok == 0 || result.pbData.is_null() {
            return Err(());
        }
        Ok(ProtectedBuffer(result))
    }
}

impl Store {
    pub fn open() -> Result<Self, ()> {
        unsafe {
            let mut path = null_mut();
            if SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, null_mut(), &mut path) != 0
                || path.is_null()
            {
                return Err(());
            }
            let mut n = 0;
            while *path.add(n) != 0 {
                n += 1;
            }
            let mut folder =
                PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(path, n)));
            CoTaskMemFree(path.cast());
            folder.push("NetBruh");
            Ok(Self(folder))
        }
    }
    pub(crate) fn root(&self) -> &std::path::Path {
        &self.0
    }

    pub(crate) fn logs(&self) -> PathBuf {
        self.0.join("Logs")
    }

    pub(crate) fn write_atomic(&self, name: &str, bytes: &[u8]) -> Result<(), ()> {
        fs::create_dir_all(&self.0).map_err(|_| ())?;
        let stage = self.0.join(format!("{name}.tmp"));
        let dest = self.0.join(name);
        let mut file = fs::File::create(&stage).map_err(|_| ())?;
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| ())?;
        drop(file);
        unsafe {
            if MoveFileExW(
                utf16(stage.as_os_str()).as_ptr(),
                utf16(dest.as_os_str()).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            ) == 0
            {
                return Err(());
            }
        }
        Ok(())
    }

    pub fn load(&self) -> Result<Book, ()> {
        let file = match fs::File::open(self.0.join("owner.nbd")) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut b = Book::default();
                b.ledger.phase = u64::from_le_bytes(super::random().ok_or(())?) % 120;
                return Ok(b);
            }
            Err(_) => return Err(()),
            Ok(file) => file,
        };
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| ())?;
        if bytes.len() as u64 > LIMIT {
            return Err(());
        }
        let raw = protect(&mut bytes, false)?;
        drop(bytes);
        let data = raw.bytes().strip_prefix(MAGIC).ok_or(())?;
        let mut book: Book = bincode::DefaultOptions::new()
            .with_limit(LIMIT)
            .reject_trailing_bytes()
            .deserialize(data)
            .map_err(|_| ())?;
        if !book.valid() {
            return Err(());
        }
        // Establish chronological bounds once, including for older data.
        if !book.history.is_sorted_by_key(|e| e.at) {
            book.history_mut().sort_by_key(|e| e.at);
        }
        if self.0.join("paused").try_exists().unwrap_or(true) {
            book.policy_mut().armed = false;
        }
        Ok(book)
    }
    pub fn stop(&self) -> Result<(), ()> {
        fs::create_dir_all(&self.0).map_err(|_| ())?;
        fs::File::create(self.0.join("paused"))
            .and_then(|f| f.sync_all())
            .map_err(|_| ())
    }
    pub fn save(&self, b: &Book, explicit_arm: bool) -> Result<(), ()> {
        if !b.valid() {
            return Err(());
        }
        // Reserve an estimate only. The serialization and file limits below
        // still enforce the same format and size bound.
        let mut raw = Vec::with_capacity(96 + b.history.len() * 8 + b.policy.rows.len() * 128);
        raw.extend_from_slice(MAGIC);
        bincode::DefaultOptions::new()
            .with_limit(LIMIT)
            .serialize_into(&mut raw, b)
            .map_err(|_| ())?;
        let sealed = protect(&mut raw, true);
        raw.fill(0);
        drop(raw);
        let sealed = sealed?;
        let bytes = sealed.bytes();
        if bytes.len() as u64 > LIMIT {
            return Err(());
        }
        self.write_atomic("owner.nbd", bytes)?;
        if explicit_arm && b.policy.armed {
            match fs::remove_file(self.0.join("paused")) {
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                _ => return Err(()),
            }
        }
        Ok(())
    }
}

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = w!("NetBruh");
fn command() -> Result<Vec<u16>, ()> {
    let exe = std::env::current_exe().map_err(|_| ())?;
    let mut text = OsString::from("\"");
    text.push(exe);
    text.push("\" --tray");
    let value = utf16(&text);
    if value.len() > 260 {
        return Err(());
    }
    Ok(value)
}

pub fn startup() -> Result<bool, ()> {
    let mut data = [0u16; 261];
    let mut size = std::mem::size_of_val(&data) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    match code {
        ERROR_FILE_NOT_FOUND => Ok(false),
        ERROR_SUCCESS if data.get(..(size / 2) as usize) == Some(command()?.as_slice()) => Ok(true),
        _ => Err(()),
    }
}

pub fn set_startup(on: bool) -> Result<(), ()> {
    if startup()? == on {
        return Ok(());
    }
    let code = unsafe {
        if on {
            let v = command()?;
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                v.as_ptr().cast(),
                (v.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME)
        }
    };
    if code == ERROR_SUCCESS && startup()? == on {
        Ok(())
    } else {
        Err(())
    }
}
