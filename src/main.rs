#![windows_subsystem = "windows"]

use windows_sys::{
    core::w,
    Win32::{
        System::LibraryLoader::{SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32},
        UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR},
    },
};

fn main() {
    // The delay-load helper resolves only system DLLs. Restrict its search
    // in this process before any worker can request an optional check.
    unsafe {
        if SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) == 0 {
            MessageBoxW(
                std::ptr::null_mut(),
                w!("Windows could not restrict library loading to the system directory. NetBruh did not start."),
                w!("NetBruh"),
                MB_ICONERROR,
            );
            return;
        }
    }
    netbruh::desktop();
}
