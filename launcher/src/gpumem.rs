//! AURIX 0.4.34: the card's memory other programs hold, by Windows' "GPU Process Memory"
//! counters (what Task Manager shows as a process's dedicated GPU memory).
//!
//! An animated wallpaper, the driver's recorder or a browser can hold 1 to 2 GB of an 8 GB card.
//! Windows then gives the game a smaller budget, the game runs past it and the system pages the
//! card's memory: on an RX 5700 XT (26/12) the budget fell from 7.4 GB to 5.5-6.2 GB with the
//! Radeon Software service holding 1.4 GB and a video wallpaper 0.6 GB, and every submission of
//! the game's waited 3 to 5 times longer to start. The cost panel says the heaviest by name.
//!
//! Read on a thread of its own every few seconds; the panel only takes the last reading.

use std::collections::HashMap;
use std::sync::{Mutex, Once};
use std::time::Duration;

/// A program and the card memory it holds, in GB.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder {
    pub name: String,
    pub gb: f64,
}

/// Below this a program is left out of the list.
const LEAST_GB: f64 = 0.1;

/// How often the counters are read.
const EVERY: Duration = Duration::from_secs(5);

static HELD: Mutex<Vec<Holder>> = Mutex::new(Vec::new());
static STARTED: Once = Once::new();

/// The other programs holding card memory, heaviest first: empty until the first reading, and
/// where the counters cannot be read. Starts the reading thread on the first call.
pub fn others() -> Vec<Holder> {
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("gpumem".into()).spawn(run);
    });
    HELD.lock().map(|h| h.clone()).unwrap_or_default()
}

/// The total of [`others`].
pub fn total(holders: &[Holder]) -> f64 {
    holders.iter().map(|h| h.gb).sum()
}

fn run() {
    let Some(query) = Query::open() else { return };
    let own = std::process::id();
    loop {
        if let Some(raw) = query.read() {
            let names = names_of(&raw, own);
            let held = group(&raw, &names, own);
            if let Ok(mut h) = HELD.lock() {
                *h = held;
            }
        }
        std::thread::sleep(EVERY);
    }
}

/// One counter instance: its process, its adapter and the bytes it holds.
#[derive(Clone, Debug, PartialEq)]
struct Raw {
    pid: u32,
    luid: String,
    bytes: u64,
}

/// "pid_14848_luid_0x00000000_0x0000D1C2_phys_0" → (14848, "0x00000000_0x0000D1C2").
fn parse_instance(name: &str) -> Option<(u32, String)> {
    let rest = name.strip_prefix("pid_")?;
    let (pid, rest) = rest.split_once('_')?;
    let rest = rest.strip_prefix("luid_")?;
    let luid = rest.split("_phys").next().unwrap_or(rest);
    Some((pid.parse().ok()?, luid.to_owned()))
}

/// Processes of the game, of the launcher and of Windows itself: never listed (nothing to close).
fn left_out(exe: &str) -> bool {
    matches!(
        exe,
        "aurix.exe"
            | "larp.exe"
            | "aurix launcher.exe"
            | "dwm.exe"
            | "csrss.exe"
            | "explorer.exe"
            | "system"
            | "registry"
            | "searchhost.exe"
            | "startmenuexperiencehost.exe"
            | "shellexperiencehost.exe"
            | "textinputhost.exe"
            | "lockapp.exe"
    )
}

/// The name a player knows a program by, from its file name and path (lower case).
fn friendly(exe: &str, path: &str) -> String {
    if path.contains("livelywallpaper") {
        return "Lively Wallpaper".into();
    }
    let known = match exe {
        "amdrsserv.exe" | "amdrssrcext.exe" | "radeonsoftware.exe" | "amdow.exe" | "cncmd.exe" => "Radeon Software",
        "wallpaper32.exe" | "wallpaper64.exe" | "webwallpaper32.exe" => "Wallpaper Engine",
        "chrome.exe" => "Chrome",
        "msedge.exe" => "Edge",
        "msedgewebview2.exe" => "Edge WebView2",
        "firefox.exe" => "Firefox",
        "opera.exe" | "opera_gx.exe" => "Opera",
        "brave.exe" => "Brave",
        "discord.exe" => "Discord",
        "obs64.exe" | "obs32.exe" => "OBS",
        "steamwebhelper.exe" | "steam.exe" => "Steam",
        "spotify.exe" => "Spotify",
        "nvidia share.exe" | "nvcontainer.exe" => "NVIDIA",
        _ => "",
    };
    if !known.is_empty() {
        return known.into();
    }
    exe.strip_suffix(".exe").unwrap_or(exe).to_owned()
}

/// The readings grouped by program on the card most memory is held on (the game's card: an
/// integrated one beside it holds little as dedicated), the game's, the launcher's and Windows'
/// own left out; `names`: each process's file name and path, lower case.
fn group(raw: &[Raw], names: &HashMap<u32, (String, String)>, own: u32) -> Vec<Holder> {
    let mut by_card: HashMap<&str, u64> = HashMap::new();
    for r in raw {
        *by_card.entry(r.luid.as_str()).or_default() += r.bytes;
    }
    let Some(card) = by_card.into_iter().max_by_key(|&(_, b)| b).map(|(l, _)| l.to_owned()) else {
        return Vec::new();
    };
    let mut by_name: HashMap<String, u64> = HashMap::new();
    for r in raw.iter().filter(|r| r.luid == card && r.pid != own && r.pid > 4) {
        let Some((exe, path)) = names.get(&r.pid) else { continue };
        if left_out(exe) {
            continue;
        }
        *by_name.entry(friendly(exe, path)).or_default() += r.bytes;
    }
    let mut held: Vec<Holder> = by_name
        .into_iter()
        .map(|(name, b)| Holder { name, gb: b as f64 / f64::from(1u32 << 30) })
        .filter(|h| h.gb >= LEAST_GB)
        .collect();
    held.sort_by(|a, b| b.gb.total_cmp(&a.gb).then_with(|| a.name.cmp(&b.name)));
    held
}

/// The file name and path (lower case) of each process that holds 64 MB or more.
fn names_of(raw: &[Raw], own: u32) -> HashMap<u32, (String, String)> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let mut held: HashMap<u32, u64> = HashMap::new();
    for r in raw {
        *held.entry(r.pid).or_default() += r.bytes;
    }
    let mut names = HashMap::new();
    // SAFETY: a snapshot of our own, walked with a sized entry; each process opened for a query
    // only and closed; the snapshot closed at the end.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return names;
        }
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut entry) != 0;
        while more {
            let pid = entry.th32ProcessID;
            if pid != own && held.get(&pid).is_some_and(|&b| b >= 64 << 20) {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let exe = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
                let mut path = String::new();
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if !h.is_null() {
                    let mut buf = [0u16; 1024];
                    let mut n = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n) != 0 {
                        path = String::from_utf16_lossy(&buf[..n as usize]).to_lowercase();
                    }
                    CloseHandle(h);
                }
                names.insert(pid, (exe, path));
            }
            more = Process32NextW(snap, &mut entry) != 0;
        }
        CloseHandle(snap);
    }
    names
}

/// The PDH query of `\GPU Process Memory(*)\Dedicated Usage`, open for the launcher's life.
struct Query {
    query: windows_sys::Win32::System::Performance::PDH_HQUERY,
    counter: windows_sys::Win32::System::Performance::PDH_HCOUNTER,
}

// SAFETY: the handles are used by the reading thread alone.
unsafe impl Send for Query {}

impl Query {
    fn open() -> Option<Query> {
        use windows_sys::Win32::System::Performance::{PdhAddEnglishCounterW, PdhCloseQuery, PdhOpenQueryW};
        let path = crate::paths::wide(r"\GPU Process Memory(*)\Dedicated Usage");
        let mut query = std::ptr::null_mut();
        let mut counter = std::ptr::null_mut();
        // SAFETY: out pointers to locals; the path is NUL-terminated and outlives the call.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                PdhCloseQuery(query);
                return None;
            }
        }
        Some(Query { query, counter })
    }

    /// One reading of every instance.
    fn read(&self) -> Option<Vec<Raw>> {
        use windows_sys::Win32::System::Performance::{
            PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_MORE_DATA, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
        };
        // SAFETY: the query and counter are open; the buffer is sized by the first call, aligned
        // for the items it holds, and read only up to the count the second call gives.
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut size, mut count) = (0u32, 0u32);
            let first = PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LARGE, &mut size, &mut count, std::ptr::null_mut());
            if first != PDH_MORE_DATA || size == 0 {
                return None;
            }
            let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buf: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> = vec![Default::default(); (size as usize).div_ceil(item) + 1];
            let mut size = (buf.len() * item) as u32;
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LARGE, &mut size, &mut count, buf.as_mut_ptr()) != 0 {
                return None;
            }
            let mut out = Vec::with_capacity(count as usize);
            for it in buf.iter().take(count as usize) {
                if it.szName.is_null() || it.FmtValue.CStatus != 0 {
                    continue;
                }
                let mut len = 0;
                while *it.szName.add(len) != 0 {
                    len += 1;
                }
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(it.szName, len));
                let Some((pid, luid)) = parse_instance(&name) else { continue };
                let bytes = it.FmtValue.Anonymous.largeValue.max(0) as u64;
                out.push(Raw { pid, luid, bytes });
            }
            Some(out)
        }
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: the query is open and closed once.
        unsafe {
            windows_sys::Win32::System::Performance::PdhCloseQuery(self.query);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn an_instance_name_gives_its_process_and_card() {
        assert_eq!(
            parse_instance("pid_14848_luid_0x00000000_0x0000D1C2_phys_0"),
            Some((14848, "0x00000000_0x0000D1C2".to_owned()))
        );
        assert_eq!(parse_instance("_Total"), None);
        assert_eq!(parse_instance("pid_x_luid_0x0_0x1_phys_0"), None);
    }

    #[test]
    fn programs_are_grouped_by_name_on_the_game_card_without_the_game_and_windows() {
        let card = "0x0_0xD1C2".to_owned();
        let igpu = "0x0_0x0001".to_owned();
        let raw = vec![
            Raw { pid: 10, luid: card.clone(), bytes: GB + GB / 2 },
            Raw { pid: 11, luid: card.clone(), bytes: GB / 4 },
            Raw { pid: 20, luid: card.clone(), bytes: 3 * GB / 5 },
            Raw { pid: 30, luid: card.clone(), bytes: 5 * GB },
            Raw { pid: 40, luid: card.clone(), bytes: GB / 4 },
            Raw { pid: 50, luid: card.clone(), bytes: GB / 20 },
            Raw { pid: 60, luid: igpu.clone(), bytes: GB / 2 },
            Raw { pid: 99, luid: card.clone(), bytes: GB },
        ];
        let names: HashMap<u32, (String, String)> = [
            (10, ("amdrsserv.exe", r"c:\program files\amd\cnext\cnext\amdrsserv.exe")),
            (11, ("radeonsoftware.exe", "")),
            (20, ("mpv.exe", r"c:\program files\windowsapps\12030rocksdanister.livelywallpaper_x64\build\plugins\mpv\mpv.exe")),
            (30, ("aurix.exe", "")),
            (40, ("dwm.exe", "")),
            (50, ("discord.exe", "")),
            (60, ("chrome.exe", "")),
            (99, ("aurix launcher.exe", "")),
        ]
        .into_iter()
        .map(|(p, (e, a))| (p, (e.to_owned(), a.to_owned())))
        .collect();
        let held = group(&raw, &names, 99);
        let got: Vec<(&str, String)> = held.iter().map(|h| (h.name.as_str(), format!("{:.2}", h.gb))).collect();
        assert_eq!(got, vec![("Radeon Software", "1.75".to_owned()), ("Lively Wallpaper", "0.60".to_owned())]);
        assert!((total(&held) - 2.35).abs() < 1e-9);
    }

    #[test]
    fn an_unknown_program_keeps_its_file_name() {
        assert_eq!(friendly("someapp.exe", ""), "someapp");
        assert_eq!(friendly("wallpaper64.exe", ""), "Wallpaper Engine");
    }
}
