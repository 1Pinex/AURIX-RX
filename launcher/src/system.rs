//! The PC as the launcher reads it: the graphics card the layer runs on and its memory, an NVIDIA
//! card anywhere in it, the screen and its refresh rate, the RAM and the page files; the
//! suggestion of options for it, and the warning when Windows cannot give a run enough memory.

use crate::paths::{Layer, wide};
use crate::texts::{Lang, fmt, text};

/// The sizes `larp.exe` takes (`larp-game`'s resolution option): 16:9, then wide and 16:10.
pub const RES_SIZES: [&str; 12] =
    ["3840x2160", "2560x1440", "1920x1080", "1664x936", "1600x900", "1280x720", "5120x2160", "3840x1600", "3440x1440", "2560x1080", "5120x1440", "3840x1080"];

#[derive(Clone, Debug)]
pub struct Hardware {
    pub gpu: String,
    pub vram_gb: f64,
    pub screen_w: u32,
    pub screen_h: u32,
    pub hz: u32,
    pub ram_gb: f64,
    /// The processor's threads (0: not known).
    pub threads: usize,
}

/// A registry value's text, or `None`.
fn reg_text(key: &str, name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_MULTI_SZ, RRF_RT_REG_SZ, RegGetValueW};
    let (k, n) = (wide(key), wide(name));
    let mut buf = vec![0u16; 8192];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: terminated names; a buffer of `size` bytes.
    let ok = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, k.as_ptr(), n.as_ptr(), RRF_RT_REG_SZ | RRF_RT_REG_MULTI_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size)
    } == 0;
    ok.then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
}

fn reg_u64(key: &str, name: &str) -> Option<u64> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_ANY, RegGetValueW};
    let (k, n) = (wide(key), wide(name));
    let mut buf = [0u8; 8];
    let mut size = 8u32;
    // SAFETY: terminated names; eight bytes.
    let ok = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, k.as_ptr(), n.as_ptr(), RRF_RT_ANY, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) } == 0;
    ok.then(|| match size {
        4 => u64::from(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]])),
        8 => u64::from_le_bytes(buf),
        _ => 0,
    })
}

const DISPLAY_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

/// The display adapters the registry lists: (name, provider, memory bytes).
fn adapters() -> Vec<(String, String, u64)> {
    (0..32)
        .filter_map(|i| {
            let key = format!(r"{DISPLAY_CLASS}\{i:04}");
            let name = reg_text(&key, "DriverDesc")?;
            let provider = reg_text(&key, "ProviderName").unwrap_or_default();
            let mem = reg_u64(&key, "HardwareInformation.qwMemorySize").or_else(|| reg_u64(&key, "HardwareInformation.MemorySize")).unwrap_or(0);
            Some((name, provider, mem))
        })
        .collect()
}

/// An NVIDIA card in this PC (`LARP_LAUNCHER_NVIDIA=1` says yes, for testing).
pub fn has_nvidia() -> bool {
    std::env::var("LARP_LAUNCHER_NVIDIA").is_ok_and(|v| v.trim() == "1")
        || adapters().iter().any(|(n, p, _)| n.to_ascii_uppercase().contains("NVIDIA") || p.to_ascii_uppercase().contains("NVIDIA"))
}

/// The RAM in bytes, and the commit limit (RAM and page files) in bytes.
pub fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a sized structure.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (0, 0);
    }
    (m.ullTotalPhys, m.ullTotalPageFile)
}

/// The primary screen's size in pixels and its refresh rate.
fn screen() -> (u32, u32, u32) {
    use windows_sys::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: the primary display's current mode, a sized structure.
    if unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut mode) } == 0 {
        return (1920, 1080, 60);
    }
    (mode.dmPelsWidth.max(1), mode.dmPelsHeight.max(1), if mode.dmDisplayFrequency > 1 { mode.dmDisplayFrequency } else { 60 })
}

/// What `larp.exe adapter` says: the card the layer runs on (`name\tMiB\t0xVVVV`).
fn layer_adapter(layer: &Layer) -> Option<(String, f64)> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new(&layer.exe).arg("adapter").creation_flags(0x0800_0000).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().rev().find(|l| l.contains('\t'))?;
    let mut parts = line.split('\t');
    let name = parts.next()?.trim().to_owned();
    let mib = parts.next()?.trim().parse::<f64>().ok()?;
    Some((name, mib / 1024.0))
}

pub fn hardware(layer: Option<&Layer>) -> Hardware {
    let (mut gpu, mut vram_gb) = layer.and_then(layer_adapter).unwrap_or_else(|| ("?".to_owned(), 0.0));
    if vram_gb <= 0.0
        && let Some((name, _, mem)) = adapters().into_iter().max_by_key(|a| a.2)
        && mem > 0
    {
        gpu = name;
        vram_gb = mem as f64 / f64::from(1u32 << 30);
    }
    let (w, h, hz) = screen();
    let (ram, _) = memory();
    Hardware { gpu, vram_gb, screen_w: w, screen_h: h, hz, ram_gb: ram as f64 / f64::from(1u32 << 30), threads: std::thread::available_parallelism().map_or(0, std::num::NonZero::get) }
}

/// The suggestion for `hw`, as `launcher.ini`'s keys and values: resolution, upscaler, frame
/// rate, texture detail, streaming budget, draw distance, pedestrians and traffic. `helixsr`:
/// HelixSR's DLSS is built in `bin\helixsr`, so DLSS runs here without an RTX card.
pub fn recommendation(hw: &Hardware, helixsr: bool) -> Vec<(&'static str, String)> {
    let screen = format!("{}x{}", hw.screen_w, hw.screen_h);
    let sizes: Vec<(&str, u32, u32)> = RES_SIZES
        .iter()
        .map(|s| {
            let (w, h) = s.split_once('x').unwrap_or(("0", "0"));
            (*s, w.parse().unwrap_or(0), h.parse().unwrap_or(0))
        })
        .collect();
    let res = if RES_SIZES.contains(&screen.as_str()) {
        screen
    } else {
        let aspect = f64::from(hw.screen_w) / f64::from(hw.screen_h.max(1));
        let fit: Vec<_> = sizes.iter().filter(|s| s.1 <= hw.screen_w && s.2 <= hw.screen_h).collect();
        let largest = |want: f64| {
            fit.iter()
                .filter(|s| (f64::from(s.1) / f64::from(s.2) - want).abs() < 0.05)
                .max_by_key(|s| u64::from(s.1) * u64::from(s.2))
                .map(|s| s.0.to_owned())
        };
        largest(aspect).or_else(|| largest(16.0 / 9.0)).unwrap_or_else(|| "1280x720".to_owned())
    };
    let h: u32 = res.split_once('x').and_then(|(_, h)| h.parse().ok()).unwrap_or(1080);
    let v = hw.vram_gb;
    let mut upscaler = if v >= 15.0 {
        if h <= 1440 { "fsr native" } else { "fsr quality" }
    } else if v >= 11.0 {
        if h <= 1080 {
            "fsr native"
        } else if h <= 1440 {
            "fsr quality"
        } else {
            "fsr balanced"
        }
    } else if v >= 7.0 {
        if h <= 1080 {
            "fsr quality"
        } else if h <= 1440 {
            "fsr balanced"
        } else {
            "fsr performance"
        }
    } else {
        "fsr performance"
    }
    .to_owned();
    let g = hw.gpu.to_ascii_uppercase();
    if (g.contains("NVIDIA") && g.contains("RTX")) || helixsr {
        upscaler = upscaler.replacen("fsr ", "dlss ", 1);
    }
    let rate = if hw.hz >= 59 {
        "60"
    } else if hw.hz >= 40 {
        "40"
    } else {
        "30"
    };
    let tier = Memory::of(v);
    // A card without mesh shaders (RX 5000, Vega, Polaris, GTX): the layer runs the mesh
    // programs as compute passes (mesh records), and the frame is the processor's: an RX 5700 XT
    // played at a median of 11 frames a second on an i3-10105 and 21 to 24 on a Ryzen 5 5600
    // No native there: at most quality, or DLSS quality through HelixSR.
    // AURIX: quality, not the base's balanced: FSR quality ran inside the RX 5700 XT's 8 GB for a
    // 49-minute run (Ryzen 7 5700X, 17 to 25 frames a second in the city). And the frame rate the
    // screen's, as AURIX's own setup has it (the base capped these cards at 30).
    if no_mesh_shaders(&g) {
        upscaler = match upscaler.as_str() {
            "dlss native" => "dlss quality",
            "fsr native" => "fsr quality",
            other => other,
        }
        .to_owned();
    }
    // AURIX 0.4.1: what is streamed and drawn, by the card's memory. 0.4.0 held an 8 GB card to
    // 2000 MB of streaming, textures 2 levels down and half the draw distance: about 6 GB on the
    // RX 5700 XT, but streets filled in as one walked, came back broken on a turn back, and the
    // map was slow to open and close (the title waiting on its pool). Now 8 GB cards get the
    // title's own pool, which the layer lets grow while it is refused and the card has room (the
    // elastic budget, `larp-orcamento-elastico`), a level down (the base's own for 8 GB; the
    // layer drops one more by itself if the card stays full), and a Performance world (80%
    // draw distance, 65% people and cars). Under 7 GB: a budget and a lighter world still.
    let (texture, budget) = match tier {
        Memory::Large => ("full", "default"),
        Memory::Eight => ("1 level down", "default"),
        // AURIX 0.4.26: the layer sizes the streaming budget to the card by itself at the default
        // (1400 MB on 6 GB, 900 MB on 4 GB, growing while the card has room): a fixed 2500 or
        // 2000 MB filled these cards past their budget.
        Memory::Six => ("2 levels down", "default"),
        Memory::Four => ("2 levels down", "default"),
    };
    // AURIX 0.4.2: the least anisotropic filtering, by the card's memory (`LARP_ANISOTROPY`):
    // sharper ground and streets at an angle for a little of the card's bandwidth.
    let mut anisotropy = match tier {
        Memory::Large => "16",
        Memory::Eight => "8",
        Memory::Six => "8",
        Memory::Four => "4",
    };
    // AURIX 0.4.2: the world's load, lighter for the frame rate: 0.4.1's 80% draw distance and
    // 65% people and cars ran the street at 13 to 15 frames a second on an RX 5700 XT (Ryzen 7
    // 5700X); the layer's notes have 50% draw distance at 18 to 20 where 100% gave 14.8.
    let (mut draw, mut crowd, mut traffic) = match tier {
        Memory::Large => (100, 75, 75),
        Memory::Eight => (60, 50, 50),
        Memory::Six => (50, 40, 40),
        Memory::Four => (40, 25, 25),
    };
    // Under 24 GB of RAM (16 GB, the least AURIX asks for): a lighter world, the far objects,
    // people and cars being what the game keeps in RAM. Not yet measured.
    if hw.ram_gb > 0.0 && hw.ram_gb < 24.0 {
        (draw, crowd, traffic) = (draw.min(60), crowd.min(40), traffic.min(40));
    }
    // AURIX 0.4.33: a processor of eight threads or fewer sets the pace, not the card: people, cars and far objects are its
    // work (an RX 5700 XT ran at half the frame rate on one of four cores).
    if hw.threads > 0 && hw.threads <= 8 {
        (draw, crowd, traffic) = (draw.min(50), crowd.min(40), traffic.min(40));
    }
    // And a card with much memory and less speed (RX 7600 XT, 6700 XT, 9060 XT) is not given the fastest ones' world.
    let speed = crate::perf::gpu_speed(&hw.gpu);
    if let Some(speed) = speed {
        let most = if speed >= 1.5 {
            (100, 75, 75)
        } else if speed >= 1.3 {
            (80, 60, 60)
        } else {
            (60, 50, 50)
        };
        (draw, crowd, traffic) = (draw.min(most.0), crowd.min(most.1), traffic.min(most.2));
    }
    // AURIX 0.4.2: an entry card (RX 5500 XT and 5300, the RX 400 and 500) has half an RX 5700
    // XT's compute and a narrower bus, whatever its memory: the lighter world, one step more of
    // upscaling and 4x filtering. Not measured on such a card.
    if entry_card(&g) {
        (draw, crowd, traffic) = (draw.min(50), crowd.min(40), traffic.min(40));
        anisotropy = "4";
        upscaler = match upscaler.as_str() {
            "fsr quality" => if h <= 1080 { "fsr balanced" } else { "fsr performance" },
            "fsr balanced" => "fsr performance",
            other => other,
        }
        .to_owned();
    }
    if let Some(speed) = speed {
        let size = res.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1920, 1080));
        upscaler = crate::perf::upscaler_for(speed, &upscaler, size, [draw, crowd, traffic]);
    }
    let pct = |n: u32| format!("{n}%");
    let mut all = vec![
        ("resolution", res),
        ("upscaler", upscaler),
        ("frame_rate", rate.to_owned()),
        ("texture_detail", texture.to_owned()),
        ("stream_budget", budget.to_owned()),
        ("anisotropy", anisotropy.to_owned()),
        ("draw_scale", pct(draw)),
        ("crowd_density", pct(crowd)),
        ("traffic_density", pct(traffic)),
        // AURIX 0.4.34: the smooth pace at the frame rate (it was off from 0.4.26, for the
        // least lag). At 20 to 30 frames a second without it each frame takes 35 to 60 ms and
        // the pad waits behind the card: a native play had 95% of the
        // frames within 59 to 66 ms, 0.4.33 with `smooth = 60` within 39 to 44 at the
        // same frame rate, and the pace keeps the card from running behind the pad
        // (`larp-gpu` `pacer.rs`). With frame generation it counts what is shown.
        // AURIX 0.4.34: `auto`, not the frame rate: 60 on a card that keeps 20 to 25 is a number it does
        // not keep, and the pace is let go (late read only, no even step: an RX 5700 XT at 75 Hz,
        // 2026-12-26); `auto` takes the even step the card keeps (18.75 or 25 at 75 Hz, 20 or 30 at 60).
        // AURIX 0.4.34, 2026-12-26: off again. A same-match A/B at native (RX 5700 XT, 75 Hz,
        // switched live): off 27.5 frames a second up to 6 thousand draws, 95% of the frames within 46 ms,
        // the pad to the card's end of the frame 91 ms; auto 21.0, 59 ms, 88 ms. Held to 18.75 or 25, a
        // card that keeps 22 to 28 lost its frames and its evenness both, and the lag was felt.
        ("smooth", "off".to_owned()),
    ];
    // AURIX 0.4.32: under 5 GB what is left takes the last of the card, by the launcher's own
    // account ([`crate::perf::vram_fit`]): no made frames (0.45 GB and more), and the Series S's
    // smaller buffers. Not measured on such a card.
    if tier == Memory::Four {
        all.extend([("console", "series-s".to_owned()), ("frame_generation", "off".to_owned())]);
    }
    all
}

/// The card's memory as AURIX sizes the game for it. An unknown size (0) is taken as 8 GB: the
/// textures a card of 8 GB gets are safe on a bigger one, the full ones are not on a smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// 9 GB and more: full textures, the layer's own budget.
    Large,
    /// 7 to 9 GB (an 8 GB card reports a little under 8): AURIX's tested setup.
    Eight,
    /// 5 to 7 GB (RX 5600 XT, 6 GB): "Placa leve".
    Six,
    /// Under 5 GB (RX 5500 XT 4 GB): "Placa leve" with a shorter draw distance.
    Four,
}

impl Memory {
    pub fn of(vram_gb: f64) -> Memory {
        match vram_gb {
            v if v >= 9.0 => Memory::Large,
            v if v >= 7.0 || v <= 0.0 => Memory::Eight,
            v if v >= 5.0 => Memory::Six,
            _ => Memory::Four,
        }
    }
}

/// AURIX 0.4.34: a card the game traces rays on, by its name: a known one with mesh shaders (the RX 6000 and later, an
/// RTX). Its ray tracing is the launcher's option (`ray_tracing`) and holds video memory ([`crate::perf::vram_fit`]).
pub fn ray_tracing_card(gpu: &str) -> bool {
    !gpu.is_empty() && gpu != "?" && !no_mesh_shaders(&gpu.to_ascii_uppercase())
}

/// A card the layer draws without mesh shaders, by its name: AMD's RX 5000 (RDNA 1), Vega and
/// the RX 400 / 500 (Polaris), NVIDIA's GTX (Pascal, Turing without RTX).
pub fn no_mesh_shaders(gpu_upper: &str) -> bool {
    let g = gpu_upper;
    if g.contains("NVIDIA") {
        return g.contains("GTX");
    }
    if !(g.contains("RADEON") || g.contains("AMD")) {
        return false;
    }
    if g.contains("VEGA") {
        return true;
    }
    // "RX 5700 XT", "RX 5600", "RX 580", "RX 470": the model number after "RX".
    let Some(at) = g.find("RX ") else { return false };
    let digits: String = g[at + 3..].chars().take_while(char::is_ascii_digit).collect();
    match digits.len() {
        4 => digits.starts_with('5'),
        3 => digits.starts_with('4') || digits.starts_with('5'),
        _ => false,
    }
}

/// An entry card of the RX 5000 and 6000 lines (RX 5500, 5300, 6500, 6400) or the RX 400 / 500 (Polaris), by its name.
pub fn entry_card(gpu_upper: &str) -> bool {
    let g = gpu_upper;
    if g.contains("NVIDIA") || !(g.contains("RADEON") || g.contains("AMD")) {
        return false;
    }
    let Some(at) = g.find("RX ") else { return false };
    let digits: String = g[at + 3..].chars().take_while(char::is_ascii_digit).collect();
    match digits.len() {
        4 => ["55", "53", "65", "64"].iter().any(|n| digits.starts_with(n)),
        3 => digits.starts_with('4') || digits.starts_with('5'),
        _ => false,
    }
}

/// A number as .NET's `N0` gives it in `lang`: rounded, thousands by `,` (English) or `.`.
pub fn n0(value: f64, lang: Lang) -> String {
    let sep = lang.marks().0;
    crate::paths::thousands(value.max(0.0).round() as u64, sep)
}

fn free_and_total(drive: &str) -> Option<(f64, f64)> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let root = wide(&format!("{drive}\\"));
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: a terminated root path; two outputs.
    let ok = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) } != 0;
    ok.then(|| (free as f64 / f64::from(1u32 << 30), total as f64 / f64::from(1u32 << 30)))
}

/// The warning when Windows can commit less than a run needs (RAM and page files, 40 GB), or
/// `None`. A file of a fixed size counts at its maximum; one Windows manages grows only as far
/// as the drive's free space and Windows' own cap for it (three times the RAM, at least 4 GB, at
/// most an eighth of the drive). Mixed or unreadable: not judged.
pub fn memory_warning(lang: Lang) -> Option<String> {
    const NEED_GB: f64 = 40.0;
    let (ram, limit) = memory();
    if ram == 0 {
        return None;
    }
    let ram_gb = ram as f64 / f64::from(1u32 << 30);
    let files = reg_text(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "PagingFiles")?;
    let mut fixed_gb = 0.0;
    let mut managed: Vec<String> = Vec::new();
    for entry in files.split('\0') {
        let p: Vec<&str> = entry.split_whitespace().collect();
        let Some(first) = p.first() else { continue };
        let (min, max) = (p.get(1).and_then(|v| v.parse::<i64>().ok()), p.get(2).and_then(|v| v.parse::<i64>().ok()));
        let is_managed = first.starts_with('?') || p.len() < 3 || (min == Some(0) && max == Some(0));
        if is_managed {
            let drive = if first.starts_with('?') {
                std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned())
            } else {
                first.chars().take(2).collect()
            }
            .to_ascii_uppercase();
            if !managed.contains(&drive) {
                managed.push(drive);
            }
        } else {
            fixed_gb += max.unwrap_or(0) as f64 / 1024.0;
        }
    }
    let t = |k| text(lang, k);
    if !managed.is_empty() {
        if fixed_gb > 0.0 {
            return None;
        }
        let now_gb = (limit.saturating_sub(ram)) as f64 / f64::from(1u32 << 30);
        let (mut free, mut cap) = (0.0, 0.0);
        for d in &managed {
            let (f, total) = free_and_total(d)?;
            free += f;
            cap += (3.0 * ram_gb).max(4.0).min(total / 8.0);
        }
        let reach = ram_gb + (now_gb + free).min(cap);
        if reach >= NEED_GB {
            return None;
        }
        let by_disk = now_gb + free < cap && ram_gb + cap >= NEED_GB;
        let fix = if by_disk {
            fmt(t("m_memory_disk"), &[&n0((NEED_GB - reach).ceil(), lang), &managed.join(", ")])
        } else {
            fmt(t("m_memory_fixed"), &[&n0((NEED_GB - ram_gb).ceil() * 1024.0, lang)])
        };
        let now = fmt(t("m_memory_now"), &[&n0((now_gb + free).min(cap), lang)]);
        return Some(fmt(t("m_memory"), &[&n0(reach, lang), &n0(ram_gb, lang), &now, &fix]));
    }
    let reach = ram_gb + fixed_gb;
    if reach >= NEED_GB {
        return None;
    }
    let now = fmt(t("m_memory_now"), &[&n0(fixed_gb, lang)]);
    let fix = fmt(t("m_memory_fixed"), &[&n0((NEED_GB - ram_gb).ceil() * 1024.0, lang)]);
    Some(fmt(t("m_memory"), &[&n0(reach, lang), &n0(ram_gb, lang), &now, &fix]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(gpu: &str, vram: f64, w: u32, h: u32, hz: u32) -> Hardware {
        Hardware { gpu: gpu.into(), vram_gb: vram, screen_w: w, screen_h: h, hz, ram_gb: 32.0, threads: 16 }
    }

    /// A suggestion's values by key.
    fn get<'a>(r: &'a [(&str, String)], key: &str) -> &'a str {
        r.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v.as_str())
    }

    fn values<'a>(r: &'a [(&str, String)]) -> Vec<&'a str> {
        r.iter().map(|(_, v)| v.as_str()).collect()
    }

    #[test]
    fn the_suggestion_follows_the_card_and_the_screen() {
        let r = recommendation(&hw("AMD Radeon RX 7800 XT", 16.0, 2560, 1440, 165), false);
        assert_eq!(values(&r), ["2560x1440", "fsr quality", "60", "full", "default", "16", "100%", "75%", "75%", "off"]);
        // The picture follows the card: the same memory on slower and faster ones, and the same card on three screens.
        let mode = |gpu: &str, gb: f64, w: u32, h: u32| get(&recommendation(&hw(gpu, gb, w, h, 144), false), "upscaler").to_owned();
        let at = |gpu: &str, gb: f64| [(1920, 1080), (2560, 1440), (3840, 2160)].map(|(w, h)| mode(gpu, gb, w, h).replace("fsr ", ""));
        assert_eq!(at("AMD Radeon RX 9070 XT", 15.9), ["native", "quality", "performance"]);
        assert_eq!(at("AMD Radeon RX 7600 XT", 15.9), ["quality", "balanced", "performance"]);
        assert_eq!(at("AMD Radeon RX 6600", 7.98), ["quality", "performance", "performance"]);
        assert_eq!(at("AMD Radeon RX 5700 XT", 7.98), ["quality", "balanced", "performance"]);
        assert_eq!(at("AMD Radeon RX 5500 XT", 7.98), ["performance", "performance", "performance"]);
        assert_eq!(at("AMD Radeon RX 6500 XT", 3.98), ["performance", "performance", "performance"]);
        let world = |gpu: &str| get(&recommendation(&hw(gpu, 15.9, 1920, 1080, 144), false), "draw_scale").to_owned();
        assert_eq!(["AMD Radeon RX 9070 XT", "AMD Radeon RX 9060 XT", "AMD Radeon RX 7800 XT"].map(world), ["100%", "80%", "100%"]);
        // Eight threads: the processor's work is less.
        let mut four = hw("AMD Radeon RX 9070 XT", 15.9, 1920, 1080, 144);
        four.threads = 8;
        let r = recommendation(&four, false);
        assert_eq!([get(&r, "draw_scale"), get(&r, "crowd_density"), get(&r, "texture_detail")], ["50%", "40%", "full"]);
        let r = recommendation(&hw("NVIDIA GeForce RTX 4060", 8.0, 1920, 1080, 60), false);
        assert_eq!(values(&r), ["1920x1080", "dlss quality", "60", "1 level down", "default", "8", "60%", "50%", "50%", "off"]);
        // 10 GB and more: full.
        let r = recommendation(&hw("NVIDIA GeForce RTX 3080", 10.0, 1920, 1080, 60), false);
        assert_eq!(get(&r, "texture_detail"), "full");
        // 1366x768 is in no list: the largest 16:9 that fits. 6 GB: "Placa leve".
        let r = recommendation(&hw("Intel Arc", 6.0, 1366, 768, 50), false);
        assert_eq!(values(&r), ["1280x720", "fsr performance", "40", "2 levels down", "default", "8", "50%", "40%", "40%", "off"]);
        // 2560x1600 (16:10): no 16:10 size fits, the largest 16:9 does.
        let r = recommendation(&hw("AMD", 12.0, 2560, 1600, 60), false);
        assert_eq!(get(&r, "resolution"), "2560x1440");
        assert_eq!(get(&r, "upscaler"), "fsr quality");
    }

    #[test]
    fn an_rx_5700_xt_gets_aurix_own_setup() {
        // The card's memory as `larp.exe adapter` gives it: a little under 8 GB.
        let card = hw("AMD Radeon RX 5700 XT", 7.98, 1920, 1080, 120);
        assert_eq!(values(&recommendation(&card, true)), ["1920x1080", "dlss quality", "60", "1 level down", "default", "8", "60%", "50%", "50%", "off"]);
        assert_eq!(values(&recommendation(&card, false)), ["1920x1080", "fsr quality", "60", "1 level down", "default", "8", "60%", "50%", "50%", "off"]);
        // More memory and a smaller screen: still no native without mesh shaders.
        let vii = hw("Radeon RX Vega 64", 16.0, 1920, 1080, 60);
        assert_eq!(get(&recommendation(&vii, true), "upscaler"), "dlss balanced");
        assert_eq!(get(&recommendation(&vii, false), "upscaler"), "fsr balanced");
    }

    #[test]
    fn the_shipped_settings_are_the_suggestion_for_an_rx_5700_xt() {
        // config/launcher.ini of the AURIX repository, as the full zip carries it: the first open
        // on the card it was measured on asks nothing. Change both together.
        let shipped = [
            ("resolution", "1920x1080"),
            ("upscaler", "fsr quality"),
            ("frame_rate", "60"),
            ("texture_detail", "1 level down"),
            ("stream_budget", "default"),
            ("anisotropy", "8"),
            ("draw_scale", "60%"),
            ("crowd_density", "50%"),
            ("traffic_density", "50%"),
            ("smooth", "off"),
        ];
        let card = hw("AMD Radeon RX 5700 XT", 7.98, 1920, 1080, 60);
        let r = recommendation(&card, false);
        assert_eq!(r.len(), shipped.len());
        for (key, want) in shipped {
            assert_eq!(get(&r, key), want, "{key}");
        }
    }

    #[test]
    fn small_cards_and_16_gb_of_ram_get_a_lighter_world() {
        let r = recommendation(&hw("AMD Radeon RX 5500 XT", 3.98, 1920, 1080, 60), false);
        assert_eq!(values(&r), ["1920x1080", "fsr performance", "60", "2 levels down", "default", "4", "40%", "25%", "25%", "off", "series-s", "off"]);
        // The RX 5500 XT of 8 GB: its memory's textures, an entry card's world and upscaling.
        let r = recommendation(&hw("AMD Radeon RX 5500 XT", 7.98, 1920, 1080, 60), false);
        assert_eq!(values(&r), ["1920x1080", "fsr performance", "60", "1 level down", "default", "4", "50%", "40%", "40%", "off"]);
        // The RX 5600 XT of 6 GB is no entry card.
        let r = recommendation(&hw("AMD Radeon RX 5600 XT", 5.98, 1920, 1080, 60), false);
        assert_eq!(values(&r), ["1920x1080", "fsr performance", "60", "2 levels down", "default", "8", "50%", "40%", "40%", "off"]);
        let mut pc = hw("AMD Radeon RX 5700 XT", 7.98, 1920, 1080, 60);
        pc.ram_gb = 15.9;
        let r = recommendation(&pc, false);
        assert_eq!([get(&r, "draw_scale"), get(&r, "crowd_density"), get(&r, "traffic_density")], ["60%", "40%", "40%"]);
        // An unknown size is taken as 8 GB.
        assert_eq!(Memory::of(0.0), Memory::Eight);
        assert_eq!(Memory::of(9.0), Memory::Large);
        assert_eq!(Memory::of(5.9), Memory::Six);
        assert_eq!(Memory::of(4.0), Memory::Four);
    }

    #[test]
    fn numbers_as_n0() {
        assert_eq!(n0(31.6, Lang::En), "32");
        assert_eq!(n0(12288.0, Lang::En), "12,288");
        assert_eq!(n0(12288.0, Lang::Pt), "12.288");
    }

    #[test]
    fn cards_without_mesh_shaders_are_known_by_name() {
        use super::no_mesh_shaders as n;
        assert!(n("AMD RADEON RX 5700 XT"));
        assert!(n("AMD RADEON RX 580 2048SP"));
        assert!(n("RADEON RX VEGA 56"));
        assert!(n("NVIDIA GEFORCE GTX 1660 SUPER"));
        assert!(!n("AMD RADEON RX 6700 XT"));
        assert!(!n("AMD RADEON RX 7800 XT"));
        assert!(!n("NVIDIA GEFORCE RTX 3060"));
        assert!(!n("INTEL(R) ARC(TM) A770 GRAPHICS"));
        use super::entry_card as e;
        assert!(e("AMD RADEON RX 5500 XT"));
        assert!(e("AMD RADEON RX 5300"));
        assert!(e("AMD RADEON RX 580 2048SP"));
        assert!(!e("AMD RADEON RX 5700 XT"));
        assert!(!e("AMD RADEON RX 5600 XT"));
        assert!(e("AMD RADEON RX 6500 XT") && !e("AMD RADEON RX 6600"));
        assert!(!e("NVIDIA GEFORCE GTX 1650"));
    }
}
