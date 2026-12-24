//! AURIX 0.4.30: one launcher at a time for a folder. Two windows open over the same
//! `launcher.ini` each kept their own choices and wrote them over the other's (the one closed
//! last won), and PLAY in one started the game with files the other had not seen; a second start
//! now brings the open window forward and closes.
//!
//! The lock is a named mutex, held by the main thread from the start of the window to the end of
//! the process: a launcher that crashes or is ended lets it go with it (the next one finds it
//! abandoned, and takes it).

use std::path::Path;
use std::sync::Mutex;

/// The handle of the lock this launcher holds, as a number (0 when it holds none).
static HELD: Mutex<usize> = Mutex::new(0);

/// The lock's name: one for each folder (a second AURIX folder opens its own launcher), the
/// same for the folder however its path is spelled (case, a last slash).
fn name(dir: &Path) -> String {
    let path = dir.to_string_lossy().to_lowercase().replace('/', "\\");
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.trim_end_matches('\\').bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("Local\\AURIX-RX-Launcher-{h:016x}")
}

/// The name of the event the game sets for the pad's middle button twice in it: one for each folder, as the lock's.
pub fn pad_event(dir: &Path) -> String {
    name(dir).replace("-Launcher-", "-Pad-")
}

/// The folder's lock, waited for up to `wait_ms`: its handle, or None when another launcher
/// holds it.
fn hold(dir: &Path, wait_ms: u32) -> Option<usize> {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
    let wide = crate::paths::wide(&name(dir));
    // SAFETY: a terminated name; the handle returned to be kept, or closed.
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 0, wide.as_ptr());
        if h.is_null() {
            // No lock to be had: the launcher opens as it did before there was one.
            return Some(0);
        }
        let got = WaitForSingleObject(h, wait_ms);
        if got == WAIT_OBJECT_0 || got == WAIT_ABANDONED {
            Some(h as usize)
        } else {
            CloseHandle(h);
            None
        }
    }
}

/// Lets go of a lock `hold` gave, from the thread that took it.
fn let_go(h: usize) {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::ReleaseMutex;
    if h != 0 {
        // SAFETY: a handle `hold` opened, closed once.
        unsafe {
            ReleaseMutex(h as HANDLE);
            CloseHandle(h as HANDLE);
        }
    }
}

/// Takes the folder's lock for this launcher, waiting up to `wait_ms` for one that is closing
/// (the launcher an update replaces); false when another launcher holds it.
pub fn take(dir: &Path, wait_ms: u32) -> bool {
    let Some(h) = hold(dir, wait_ms) else { return false };
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let_go(std::mem::replace(&mut *held, h));
    true
}

/// Lets the lock go: right before this launcher starts the one that replaces it (after an
/// update, or opaque after a card refused the see-through window). On the main thread, the one
/// that took it.
pub fn release() {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let_go(std::mem::take(&mut *held));
}

/// The program the process `pid` runs, if it can be read.
pub fn program_of(pid: u32) -> Option<std::path::PathBuf> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let mut buf = vec![0u16; 32_768];
    let mut len = buf.len() as u32;
    // SAFETY: a process opened only to read its program's path, closed after; `len` the buffer's.
    let read = unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        ok
    };
    read.then(|| String::from_utf16_lossy(&buf[..len as usize]).into())
}

/// The folder that program is in.
fn folder_of(pid: u32) -> Option<std::path::PathBuf> {
    program_of(pid)?.parent().map(Path::to_path_buf)
}

/// Brings the launcher that holds the folder's lock forward (the window with the launcher's
/// title whose program runs from `dir`), restored when it was minimized. Nothing when its window
/// is not made yet (two starts close together: the first one opens).
pub fn show_other(dir: &Path) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    let title = crate::paths::wide(crate::TITLE);
    let (me, mine) = (std::process::id(), name(dir));
    let mut after = std::ptr::null_mut();
    // SAFETY: a terminated title; the top-level windows with it, one after the other.
    unsafe {
        loop {
            let w = FindWindowExW(std::ptr::null_mut(), after, std::ptr::null(), title.as_ptr());
            if w.is_null() {
                return;
            }
            after = w;
            let mut pid = 0;
            GetWindowThreadProcessId(w, &mut pid);
            if pid != me && folder_of(pid).is_some_and(|f| name(&f) == mine) {
                if IsIconic(w) != 0 {
                    ShowWindow(w, SW_RESTORE);
                }
                SetForegroundWindow(w);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_is_one_for_each_folder_however_it_is_spelled() {
        let a = name(Path::new(r"C:\Jogos\AURIX-beta-1.0.8"));
        assert_eq!(a, name(Path::new(r"c:\jogos\aurix-beta-1.0.8\")));
        assert_eq!(a, name(Path::new("C:/Jogos/AURIX-beta-1.0.8/")));
        assert_ne!(a, name(Path::new(r"C:\Jogos\AURIX-beta-1.0.9")));
        // The same in the game's own test.
        assert_eq!(pad_event(Path::new(r"C:\Jogos\AURIX")), "Local\\AURIX-RX-Pad-2b220991aaacfa8b");
        assert!(a.starts_with("Local\\AURIX-RX-Launcher-") && !a["Local\\".len()..].contains('\\'));
    }

    #[test]
    fn a_second_launcher_finds_the_folder_held_until_the_first_lets_go() {
        let dir = std::env::temp_dir().join(format!("aurix-single-{}", std::process::id()));
        let other = dir.join("other");
        let mine = hold(&dir, 0).expect("the first launcher takes it");
        // Another launcher (a thread here: the lock is the thread's, as a process's main thread).
        let second = |d: &Path, wait: u32| {
            let d = d.to_path_buf();
            std::thread::spawn(move || hold(&d, wait).inspect(|&h| let_go(h)).is_some()).join().unwrap()
        };
        assert!(!second(&dir, 0));
        assert!(!second(&dir, 200), "a short wait does not take it from an open launcher");
        assert!(second(&other, 0), "another folder has its own");
        let_go(mine);
        assert!(second(&dir, 0), "free once the first has let go");
        // A launcher that ended without letting go (a crash): the next one takes it.
        let d = dir.clone();
        std::thread::spawn(move || hold(&d, 0).map(|_| ())).join().unwrap().unwrap();
        assert!(second(&dir, 0));
    }

    #[test]
    fn a_launcher_is_known_by_the_folder_it_runs_from() {
        let exe = std::env::current_exe().unwrap();
        let here = folder_of(std::process::id()).expect("this test's own folder");
        assert_eq!(name(&here), name(exe.parent().unwrap()));
        assert_eq!(folder_of(0), None);
    }
}
