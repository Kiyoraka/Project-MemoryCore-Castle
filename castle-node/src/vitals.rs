//! How the machine under this node is doing: processor, memory, swap, disk, uptime, and how much memory
//! the node and the sessions it started hold. Read when asked (`GET /vitals`), never on a timer, so an
//! idle node costs nothing. Processor use is measured between two readings, so the first has none.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sysinfo::{Disks, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// A reading younger than this is given again, so many pages asking at once cost one reading.
const KEEP_FOR: Duration = Duration::from_millis(1500);

#[derive(Clone, Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub mount: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Clone, Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub host: Option<String>,
    pub os: Option<String>,
    pub processor: Option<String>,
    pub cores: usize,
    /// Processor use across all cores since the reading before, 0 to 100; `null` on the first reading.
    pub cpu_percent: Option<f32>,
    /// Load over 1, 5 and 15 minutes; `null` where the system keeps none (Windows).
    pub load: Option<[f64; 3]>,
    pub memory_total_bytes: u64,
    pub memory_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    /// The disk the node's data folder is on.
    pub disk: Option<Disk>,
    pub uptime_seconds: Option<u64>,
    /// Memory held by the node's own process.
    pub node_memory_bytes: Option<u64>,
    /// Memory held by everything the node started (its sessions and what they run).
    pub sessions_memory_bytes: u64,
    pub sessions_processes: usize,
    /// The programs using the most processor, then the most memory: up to six, busiest first.
    pub busy: Vec<Busy>,
}

#[derive(Clone, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Busy {
    pub pid: u32,
    pub name: String,
    /// Share of the whole machine's processor, 0 to 100; `null` on the first reading.
    pub cpu_percent: Option<f32>,
    pub memory_bytes: u64,
}

/// How many programs the busy list holds, and how many of them are picked for their processor use.
const BUSY: usize = 6;
const BUSY_BY_CPU: usize = 3;

struct Reader {
    system: System,
    read_at: Option<Instant>,
    last: Option<Reading>,
    /// each program has a reading of its own to be compared with
    settled: bool,
}

pub struct Vitals {
    reader: Mutex<Option<Reader>>,
    data_folder: PathBuf,
}

impl Vitals {
    pub fn new(data_folder: &Path) -> Vitals {
        Vitals { reader: Mutex::new(None), data_folder: data_folder.to_path_buf() }
    }

    /// One reading now, or the one just taken.
    pub fn read(&self) -> Reading {
        let mut guard = self.reader.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            // a system that cannot be read at all gives an empty reading, never a failure
            let Ok(system) = System::new() else { return Reading::default() };
            *guard = Some(Reader { system, read_at: None, last: None, settled: false });
        }
        let Some(reader) = guard.as_mut() else { return Reading::default() };
        if let (Some(at), Some(last)) = (reader.read_at, &reader.last) {
            if at.elapsed() < KEEP_FOR {
                return last.clone();
            }
        }
        let first = reader.read_at.is_none();
        let system = &mut reader.system;
        system.refresh_cpu_usage();
        system.refresh_memory();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_memory().with_cpu().without_tasks());

        let me = sysinfo::get_current_pid().ok();
        let (sessions_memory_bytes, sessions_processes) = me.map(|me| below(system, me)).unwrap_or((0, 0));
        let load = if cfg!(windows) { None } else { System::load_average().ok().map(|l| [l.one, l.five, l.fifteen]) };
        let reading = Reading {
            host: System::host_name().ok(),
            os: System::long_os_version().ok(),
            processor: system.cpus().first().map(|c| c.brand().trim().to_string()).filter(|b| !b.is_empty()),
            cores: system.cpus().len(),
            cpu_percent: (!first).then(|| system.global_cpu_usage().clamp(0.0, 100.0)),
            load,
            memory_total_bytes: system.total_memory(),
            memory_used_bytes: system.used_memory(),
            swap_total_bytes: system.total_swap(),
            swap_used_bytes: system.used_swap(),
            disk: disk_of(&self.data_folder),
            uptime_seconds: System::uptime().ok(),
            node_memory_bytes: me.and_then(|me| system.process(me)).map(|p| p.memory()),
            sessions_memory_bytes,
            sessions_processes,
            // on Windows sysinfo keeps nothing of a program's first reading: the second is its whole life
            // against the computer's, no measure of now
            busy: busiest(system, first || (cfg!(windows) && !reader.settled)),
        };
        reader.settled = !first;
        reader.read_at = Some(Instant::now());
        reader.last = Some(reading.clone());
        reading
    }
}

/// Up to six programs: the busiest by processor (when there is a reading to compare with), then by memory.
fn busiest(system: &System, first: bool) -> Vec<Busy> {
    let cores = system.cpus().len().max(1) as f32;
    let all: Vec<Busy> = system
        .processes()
        .iter()
        .filter(|(pid, _)| pid.as_u32() != 0) // Windows' "System Idle Process" is not a program
        .map(|(pid, p)| Busy {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu_percent: (!first).then(|| (p.cpu_usage() / cores).clamp(0.0, 100.0)),
            memory_bytes: p.memory(),
        })
        .collect();
    pick_busy(all)
}

/// The pick itself: up to three using at least 1% of the processor, most first, then the rest by memory.
pub fn pick_busy(mut all: Vec<Busy>) -> Vec<Busy> {
    let mut out = Vec::new();
    all.sort_by(|a, b| b.cpu_percent.unwrap_or(0.0).total_cmp(&a.cpu_percent.unwrap_or(0.0)));
    for busy in all.iter().filter(|b| b.cpu_percent.unwrap_or(0.0) >= 1.0).take(BUSY_BY_CPU) {
        out.push(busy.clone());
    }
    all.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
    for busy in all {
        if out.len() >= BUSY {
            break;
        }
        if !out.iter().any(|o| o.pid == busy.pid) {
            out.push(busy);
        }
    }
    out
}

/// The memory and count of every process started under `root` (not `root` itself).
fn below(system: &System, root: Pid) -> (u64, usize) {
    let processes = system.processes();
    let mut total = 0;
    let mut count = 0;
    for (pid, process) in processes {
        if *pid == root {
            continue;
        }
        // walk up to the root; a chain longer than any real one is a loop and is left out
        let mut at = process.parent();
        for _ in 0..64 {
            match at {
                Some(p) if p == root => {
                    total += process.memory();
                    count += 1;
                    break;
                }
                Some(p) => at = processes.get(&p).and_then(|parent| parent.parent()),
                None => break,
            }
        }
    }
    (total, count)
}

/// The disk whose mount point is the longest one above `folder`.
fn disk_of(folder: &Path) -> Option<Disk> {
    let folder = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let disks = Disks::new_with_refreshed_list().ok()?;
    disks
        .iter()
        .filter(|d| folder.starts_with(d.mount_point()) || strip_verbatim(&folder).starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| Disk { mount: d.mount_point().display().to_string(), total_bytes: d.total_space(), free_bytes: d.available_space() })
}

/// Windows gives a canonical path as `\\?\C:\...`; the disks are listed as `C:\`.
fn strip_verbatim(path: &Path) -> PathBuf {
    let text = path.display().to_string();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_has_this_machine_in_it_and_processor_use_from_the_second_on() {
        let vitals = Vitals::new(&std::env::temp_dir());
        let first = vitals.read();
        assert!(first.cores >= 1 && first.memory_total_bytes > 0 && first.memory_used_bytes <= first.memory_total_bytes);
        assert!(first.cpu_percent.is_none(), "nothing to measure against yet");
        assert!(first.node_memory_bytes.is_some_and(|m| m > 0));
        // asked again at once: the same reading, not a new one
        assert!(vitals.read().cpu_percent.is_none());
        std::thread::sleep(KEEP_FOR + Duration::from_millis(300));
        let second = vitals.read();
        assert!(second.cpu_percent.is_some_and(|p| (0.0..=100.0).contains(&p)));
        assert_eq!(second.busy.iter().all(|b| b.cpu_percent.is_none()), cfg!(windows), "a program's own figure comes with the third on Windows");
        std::thread::sleep(KEEP_FOR + Duration::from_millis(300));
        assert!(vitals.read().busy.iter().any(|b| b.cpu_percent.is_some()));
        let disk = second.disk.expect("the temp folder is on a disk");
        assert!(disk.total_bytes > 0 && disk.free_bytes <= disk.total_bytes);
    }

    #[test]
    fn the_busy_list_takes_the_processor_heavy_first_then_memory() {
        let b = |pid, cpu: f32, mem| Busy { pid, name: format!("p{pid}"), cpu_percent: Some(cpu), memory_bytes: mem };
        let got = pick_busy(vec![b(1, 0.2, 900), b(2, 40.0, 10), b(3, 5.0, 20), b(4, 0.0, 800), b(5, 2.0, 5), b(6, 1.5, 1), b(7, 0.0, 700), b(8, 0.0, 600)]);
        let pids: Vec<u32> = got.iter().map(|g| g.pid).collect();
        assert_eq!(pids, vec![2, 3, 5, 1, 4, 7]);
        // on the first reading there is no processor figure: memory only
        let first: Vec<Busy> = vec![Busy { pid: 9, name: "a".into(), cpu_percent: None, memory_bytes: 5 }, Busy { pid: 10, name: "b".into(), cpu_percent: None, memory_bytes: 50 }];
        assert_eq!(pick_busy(first).iter().map(|g| g.pid).collect::<Vec<_>>(), vec![10, 9]);
    }

    #[test]
    fn a_reading_is_written_in_the_contracts_names() {
        let text = serde_json::to_string(&Reading::default()).unwrap();
        for name in ["cpuPercent", "memoryTotalBytes", "memoryUsedBytes", "swapUsedBytes", "uptimeSeconds", "nodeMemoryBytes", "sessionsMemoryBytes"] {
            assert!(text.contains(name), "{name}");
        }
    }
}
