//! What this machine is: processor, memory and graphics cards, and in one line what it is good for. Read once,
//! the first time it is asked (`GET /hardware`), since hardware does not change while the node runs.
//!
//! A card's memory is read the way that does not lie: `nvidia-smi` first; then on Windows the driver's own
//! `HardwareInformation.qwMemorySize` in the registry (Windows' WMI caps a card at 4 GB, so it is never used);
//! on Linux the kernel's `/sys/class/drm`. A card whose memory cannot be read says so instead of guessing.

use serde::Serialize;
use std::process::Command;
use std::sync::OnceLock;

#[derive(Clone, Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    /// The card's own memory; `null` when it shares the system's (most built-in graphics) or could not be read.
    pub vram_bytes: Option<u64>,
    /// Where the memory figure came from: "nvidia-smi", "registry", "sysfs", or "none".
    pub source: String,
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub processor: Option<String>,
    /// Logical processors (threads).
    pub cores: usize,
    pub physical_cores: Option<usize>,
    pub memory_total_bytes: u64,
    pub gpus: Vec<Gpu>,
    /// One line on what this machine can do well, in the bands of Mei's Kondate table.
    pub good_for: String,
}

static ONCE: OnceLock<Hardware> = OnceLock::new();

/// This machine's hardware, read on the first call.
pub fn read() -> Hardware {
    ONCE.get_or_init(detect).clone()
}

fn detect() -> Hardware {
    let Ok(mut system) = sysinfo::System::new() else {
        return Hardware { processor: None, cores: 0, physical_cores: None, memory_total_bytes: 0, gpus: gpus(), good_for: good_for(&[], 0) };
    };
    system.refresh_memory();
    system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    let processor = system.cpus().first().map(|c| c.brand().trim().to_string()).filter(|b| !b.is_empty());
    let cores = system.cpus().len();
    let physical_cores = sysinfo::System::physical_core_count().ok();
    let memory_total_bytes = system.total_memory();
    let gpus = gpus();
    let good_for = good_for(&gpus, memory_total_bytes);
    Hardware { processor, cores, physical_cores, memory_total_bytes, gpus, good_for }
}

// ---- graphics cards -----------------------------------------------------------------------------------------

fn gpus() -> Vec<Gpu> {
    let from_smi = run(nvidia_smi_program(), &["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"])
        .map(|out| parse_nvidia_smi(&out))
        .unwrap_or_default();
    let mut others = if cfg!(windows) { windows_gpus() } else { linux_gpus() };
    // nvidia-smi knows NVIDIA cards best; the other reading adds the rest (built-in graphics, other makers)
    if !from_smi.is_empty() {
        others.retain(|g| !g.name.to_ascii_lowercase().contains("nvidia"));
    }
    let mut all = from_smi;
    all.extend(others);
    all
}

fn nvidia_smi_program() -> String {
    if cfg!(windows) {
        let system32 = std::env::var("SystemRoot").map(|r| format!(r"{r}\System32\nvidia-smi.exe")).unwrap_or_default();
        if !system32.is_empty() && std::path::Path::new(&system32).exists() {
            return system32;
        }
    }
    "nvidia-smi".into()
}

/// `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`: one card a line, memory in MiB.
pub fn parse_nvidia_smi(out: &str) -> Vec<Gpu> {
    out.lines()
        .filter_map(|line| {
            let (name, mib) = line.rsplit_once(',')?;
            let mib: u64 = mib.trim().parse().ok()?;
            let name = name.trim();
            (!name.is_empty()).then(|| Gpu { name: name.to_string(), vram_bytes: Some(mib * 1024 * 1024), source: "nvidia-smi".into() })
        })
        .collect()
}

const DISPLAY_CLASS: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

fn windows_gpus() -> Vec<Gpu> {
    // `reg query /s` walks every key below and can take half a minute; asking each card's key alone is fast
    let Some(list) = run("reg".into(), &["query", DISPLAY_CLASS]) else { return Vec::new() };
    let mut all = String::new();
    for key in list.lines().filter(|l| l.starts_with("HKEY_")) {
        let last = key.rsplit('\\').next().unwrap_or("");
        if last.len() == 4 && last.bytes().all(|b| b.is_ascii_digit()) {
            if let Some(out) = run("reg".into(), &["query", key.trim()]) {
                all.push_str(&out);
                all.push('\n');
            }
        }
    }
    parse_display_class(&all)
}

/// `reg query` of each card key under the display class: each card is a numbered subkey with `DriverDesc` and, from its driver,
/// `HardwareInformation.qwMemorySize` (a 64-bit number) or the older 32-bit `HardwareInformation.MemorySize`.
pub fn parse_display_class(out: &str) -> Vec<Gpu> {
    let mut found = Vec::new();
    let mut name: Option<String> = None;
    let mut wide: Option<u64> = None;
    let mut narrow: Option<u64> = None;
    let mut flush = |name: &mut Option<String>, wide: &mut Option<u64>, narrow: &mut Option<u64>| {
        if let Some(n) = name.take() {
            let vram = wide.take().or(narrow.take()).filter(|b| *b > 0);
            found.push(Gpu { name: n, vram_bytes: vram, source: if vram.is_some() { "registry" } else { "none" }.into() });
        }
        *wide = None;
        *narrow = None;
    };
    for line in out.lines() {
        if line.starts_with("HKEY_") {
            flush(&mut name, &mut wide, &mut narrow);
            // only the numbered card keys (\0000, \0001 ...), not "Properties" or "Configuration"
            let last = line.rsplit('\\').next().unwrap_or("");
            if last.len() != 4 || !last.bytes().all(|b| b.is_ascii_digit()) {
                name = None;
                continue;
            }
            name = Some(String::new());
            continue;
        }
        let Some(current) = name.as_mut() else { continue };
        let mut parts = line.split_whitespace();
        let (Some(key), Some(kind)) = (parts.next(), parts.next()) else { continue };
        let value = line.splitn(2, kind).nth(1).unwrap_or("").trim();
        match key {
            "DriverDesc" => *current = value.to_string(),
            "HardwareInformation.qwMemorySize" if kind == "REG_QWORD" => {
                wide = u64::from_str_radix(value.trim_start_matches("0x"), 16).ok();
            }
            "HardwareInformation.MemorySize" if kind == "REG_DWORD" => {
                narrow = u64::from_str_radix(value.trim_start_matches("0x"), 16).ok();
            }
            "HardwareInformation.MemorySize" if kind == "REG_BINARY" => {
                // four bytes, lowest first
                let bytes = (0..value.len() / 2).filter_map(|i| u8::from_str_radix(value.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Vec<_>>();
                if bytes.len() == 4 {
                    narrow = Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as u64);
                }
            }
            _ => {}
        }
    }
    flush(&mut name, &mut wide, &mut narrow);
    found.retain(|g| !g.name.is_empty() && !is_virtual(&g.name));
    // one card can sit under several keys; list each name once
    let mut seen = Vec::new();
    found.retain(|g| if seen.contains(&g.name) { false } else { seen.push(g.name.clone()); true });
    found
}

/// Screens Windows makes up (Remote Desktop, the fallback driver, virtual machines and streaming): not cards.
fn is_virtual(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["basic display", "basic render", "remote display", "indirect display", "hyper-v", "virtual display", "parsec", "mirror driver", "idd"]
        .iter()
        .any(|word| name.contains(word))
}

fn linux_gpus() -> Vec<Gpu> {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else { return Vec::new() };
    let names = run("lspci".into(), &["-mm"]).unwrap_or_default();
    let mut found = Vec::new();
    let mut cards: Vec<_> = entries.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    cards.sort();
    for card in cards {
        // card0, card1 ... (not card0-HDMI-A-1 and the like)
        if !card.starts_with("card") || !card[4..].bytes().all(|b| b.is_ascii_digit()) || card.len() == 4 {
            continue;
        }
        let device = format!("/sys/class/drm/{card}/device");
        let read = |file: &str| std::fs::read_to_string(format!("{device}/{file}")).ok().map(|s| s.trim().to_string());
        let vendor = read("vendor").unwrap_or_default();
        let slot = std::fs::read_link(&device).ok().and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()));
        let vram = read("mem_info_vram_total").and_then(|v| v.parse::<u64>().ok()).filter(|b| *b > 0);
        let name = slot.as_deref().and_then(|s| lspci_name(&names, s)).unwrap_or_else(|| vendor_name(&vendor).to_string());
        found.push(Gpu { name, vram_bytes: vram, source: if vram.is_some() { "sysfs" } else { "none" }.into() });
    }
    found
}

/// The device name `lspci -mm` gives for a PCI slot such as `0000:00:02.0`.
pub fn lspci_name(listing: &str, slot: &str) -> Option<String> {
    let short = slot.strip_prefix("0000:").unwrap_or(slot);
    let line = listing.lines().find(|l| l.starts_with(short))?;
    // 00:02.0 "VGA compatible controller" "Intel Corporation" "Atom/Celeron/Pentium ... Integrated Graphics" ...
    let quoted: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
    match (quoted.get(1), quoted.get(2)) {
        (Some(vendor), Some(device)) => Some(format!("{} {}", vendor.replace(" Corporation", ""), device)),
        _ => None,
    }
}

fn vendor_name(id: &str) -> &'static str {
    match id {
        "0x10de" => "NVIDIA graphics",
        "0x1002" => "AMD graphics",
        "0x8086" => "Intel graphics",
        _ => "Graphics",
    }
}

fn run(program: String, args: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let out = command.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

// ---- what it is good for ------------------------------------------------------------------------------------

const GIB: u64 = 1024 * 1024 * 1024;

/// One line in the bands of Kondate's table: by the largest card memory, or with no card of its own, by the
/// system's memory. Bands are guidance, not promises: real fit depends on the model, its size and settings.
pub fn good_for(gpus: &[Gpu], memory_total_bytes: u64) -> String {
    let vram = gpus.iter().filter_map(|g| g.vram_bytes).max().unwrap_or(0);
    // a card under 2 GB is built-in graphics borrowing system memory, not room for models
    let gb = vram as f64 / GIB as f64;
    if gb >= 23.5 {
        "Large local models (about 32B), Flux and batches of pictures, speech to text with speakers told apart".into()
    } else if gb >= 15.5 {
        "Local chat models up to about 20B, pictures with SDXL and its refiner, speech to text (large)".into()
    } else if gb >= 9.5 {
        "Local pictures (SDXL at 1024), chat models up to about 14B, speech to text (large)".into()
    } else if gb >= 7.5 {
        "Local chat models up to about 8B, SDXL pictures (tight), speech to text (medium)".into()
    } else if gb >= 3.5 {
        "Small local chat models (3B to 7B), SD 1.5 pictures, speech to text (small)".into()
    } else if memory_total_bytes >= 15 * GIB {
        "Conversations and office work; small local models on the processor only (slow)".into()
    } else {
        "Conversations and light, always-on work; no local models".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_smi_lines_give_each_card_and_its_memory() {
        let got = parse_nvidia_smi("NVIDIA GeForce RTX 3060, 12288\nNVIDIA RTX A2000, 6144\n\n");
        assert_eq!(got.len(), 2);
        assert_eq!(got[0], Gpu { name: "NVIDIA GeForce RTX 3060".into(), vram_bytes: Some(12 * GIB), source: "nvidia-smi".into() });
        assert_eq!(got[1].vram_bytes, Some(6 * GIB));
        assert!(parse_nvidia_smi("No devices were found").is_empty());
    }

    #[test]
    fn the_registry_gives_the_full_memory_where_wmi_would_say_4_gb() {
        let out = r"
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000
    DriverDesc    REG_SZ    NVIDIA GeForce RTX 3060
    HardwareInformation.qwMemorySize    REG_QWORD    0x300000000
    HardwareInformation.MemorySize    REG_BINARY    00000000

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000\Settings
    DriverDesc    REG_SZ    not a card

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0001
    DriverDesc    REG_SZ    Intel(R) UHD Graphics 620
    HardwareInformation.MemorySize    REG_BINARY    00000080

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0002
    DriverDesc    REG_SZ    Microsoft Basic Display Adapter

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0003
    DriverDesc    REG_SZ    Microsoft Remote Display Adapter

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0004
    DriverDesc    REG_SZ    Intel(R) UHD Graphics 620

HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\Properties
";
        let got = parse_display_class(out);
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!(got[0], Gpu { name: "NVIDIA GeForce RTX 3060".into(), vram_bytes: Some(12 * GIB), source: "registry".into() });
        assert_eq!(got[1].name, "Intel(R) UHD Graphics 620");
        assert_eq!(got[1].vram_bytes, Some(2 * GIB));
    }

    #[test]
    fn lspci_names_a_card_by_its_slot() {
        let listing = "00:02.0 \"VGA compatible controller\" \"Intel Corporation\" \"Atom/Celeron/Pentium Processor x5-E8000/J3xxx/N3xxx Integrated Graphics Controller\" -r35 \"Intel Corporation\" \"Device 2057\"\n00:1f.0 \"ISA bridge\" \"Intel Corporation\" \"x\"";
        assert_eq!(lspci_name(listing, "0000:00:02.0").as_deref(), Some("Intel Atom/Celeron/Pentium Processor x5-E8000/J3xxx/N3xxx Integrated Graphics Controller"));
        assert_eq!(lspci_name(listing, "0000:01:00.0"), None);
    }

    #[test]
    fn good_for_follows_the_card_then_the_memory() {
        let card = |gb: u64| vec![Gpu { name: "x".into(), vram_bytes: Some(gb * GIB), source: "nvidia-smi".into() }];
        assert!(good_for(&card(12), 16 * GIB).starts_with("Local pictures (SDXL at 1024)"));
        assert!(good_for(&card(24), 64 * GIB).starts_with("Large local models"));
        assert!(good_for(&card(8), 16 * GIB).starts_with("Local chat models up to about 8B"));
        assert!(good_for(&card(4), 16 * GIB).starts_with("Small local chat models"));
        // built-in graphics with 2 GB borrowed does not count as room for models
        assert!(good_for(&card(2), 32 * GIB).starts_with("Conversations and office work"));
        assert!(good_for(&[], 5 * GIB).starts_with("Conversations and light, always-on work"));
    }

    #[test]
    fn this_machine_reads_without_failing() {
        let hw = read();
        assert!(hw.cores >= 1 && hw.memory_total_bytes > 0);
        assert!(!hw.good_for.is_empty());
        let text = serde_json::to_string(&hw).unwrap();
        for name in ["memoryTotalBytes", "physicalCores", "goodFor", "gpus"] {
            assert!(text.contains(name), "{name}");
        }
    }
}
