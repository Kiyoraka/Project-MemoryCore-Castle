//! Ends a program and everything it started, on Windows, by asking Windows itself for the list of running programs.
//! `taskkill /T` does the same but can take seconds on a busy computer, and what it was to stop goes on meanwhile: a
//! git stopped at its time limit finished its merge all the same. It stays as the way out when this one cannot.
//!
//! Windows gives a program's number to another once it has ended. So each program found is held open until the end (a
//! held number is not given away), and one counts as a child only if it is not older than its parent.

use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_INVALID_PARAMETER, FILETIME, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE};

/// How long the programs told to end are waited for, all together.
const PATIENCE: Duration = Duration::from_secs(3);
/// More looks than any real tree needs: each one finds what was started just before its parent ended.
const LOOKS: usize = 20;

/// A program held open, so its number stays its own.
struct Held {
    pid: u32,
    born: u64,
    handle: HANDLE,
}

impl Held {
    /// None when it has ended already, or may not be touched (`Err`).
    fn open(pid: u32) -> Result<Option<Held>, ()> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid);
            if handle.is_null() {
                return if GetLastError() == ERROR_INVALID_PARAMETER { Ok(None) } else { Err(()) };
            }
            let none = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
            let (mut born, mut a, mut b, mut c) = (none, none, none, none);
            let read = GetProcessTimes(handle, &mut born, &mut a, &mut b, &mut c) != 0;
            let held = Held { pid, born: (born.dwHighDateTime as u64) << 32 | born.dwLowDateTime as u64, handle };
            if read { Ok(Some(held)) } else { Err(()) }
        }
    }

    /// Ended, and waited for until `until`. One that had ended before is ended too.
    fn end(&self, until: Instant) -> bool {
        unsafe {
            TerminateProcess(self.handle, 1);
            let left = until.saturating_duration_since(Instant::now()).as_millis() as u32;
            WaitForSingleObject(self.handle, left) == WAIT_OBJECT_0
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
        }
    }
}

/// Every running program with the number of the one that started it.
fn running() -> Option<Vec<(u32, u32)>> {
    unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if list == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut all = Vec::new();
        let mut more = Process32FirstW(list, &mut entry) != 0;
        while more {
            all.push((entry.th32ProcessID, entry.th32ParentProcessID));
            more = Process32NextW(list, &mut entry) != 0;
        }
        CloseHandle(list);
        (!all.is_empty()).then_some(all)
    }
}

/// Whether a program born at `born`, which names `parent` as its starter, was really started by it (pure): one older
/// than that parent was started by an earlier holder of the number.
fn started_by(born: u64, parent: Option<u64>) -> bool {
    parent.is_some_and(|p| born >= p)
}

/// Ends the program with this number and everything it started, and waits until they are gone.
pub fn end_tree(pid: u32) {
    if !ended(pid) {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill") // platform: windows-only
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// False when something was left that this way could not end.
fn ended(pid: u32) -> bool {
    if pid <= 4 || pid == std::process::id() {
        return true; // never the system's own, never Castle
    }
    let until = Instant::now() + PATIENCE;
    let mut tree = match Held::open(pid) {
        Ok(Some(first)) => vec![first],
        Ok(None) => return true,
        Err(()) => return false,
    };
    let mut all = tree[0].end(until);
    for _ in 0..LOOKS {
        let Some(list) = running() else { return false };
        let before = tree.len();
        // from the top down: a child found here may be the parent of the next
        let mut at = 0;
        while at < tree.len() {
            let (parent, born) = (tree[at].pid, tree[at].born);
            for &(child, _) in list.iter().filter(|(child, by)| *by == parent && *child != std::process::id()) {
                if tree.iter().any(|h| h.pid == child) {
                    continue;
                }
                match Held::open(child) {
                    Ok(Some(held)) if started_by(held.born, Some(born)) => tree.push(held),
                    Ok(_) => {}
                    Err(()) => all = false,
                }
            }
            at += 1;
        }
        if tree.len() == before {
            return all;
        }
        // parents first, so none starts another
        for held in &tree[before..] {
            all &= held.end(until);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc;

    /// A command line whose whole tree holds one pipe: the pipe closes only when the last of them is gone.
    fn tree(line: &str) -> (Child, mpsc::Receiver<()>) {
        let mut child = Command::new("cmd").arg("/C").raw_arg(line).creation_flags(0x0800_0000).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let mut pipe = child.stdout.take().unwrap();
        let (tell, gone) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = pipe.read_to_end(&mut Vec::new());
            let _ = tell.send(());
        });
        (child, gone)
    }

    fn children_of(pid: u32) -> Vec<u32> {
        running().unwrap().into_iter().filter(|(_, by)| *by == pid).map(|(child, _)| child).collect()
    }

    fn until(mut there: impl FnMut() -> bool) {
        for _ in 0..500 {
            if there() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("it never came");
    }

    #[test]
    fn a_tree_ends_whole_and_a_stranger_stays() {
        let (mut stranger, still) = tree("ping -n 60 127.0.0.1");
        let (mut child, gone) = tree("cmd /C \"cmd /C ping -n 60 127.0.0.1\"");
        // three below the first: cmd, cmd, ping
        until(|| children_of(child.id()).iter().any(|c| children_of(*c).iter().any(|g| !children_of(*g).is_empty())));
        let began = Instant::now();
        assert!(ended(child.id()), "nothing is left for taskkill");
        let took = began.elapsed();
        gone.recv_timeout(Duration::from_secs(5)).expect("the whole tree has ended");
        assert!(took < Duration::from_secs(2), "took {took:?}");
        println!("ended in {took:?}");
        let _ = child.wait();
        assert!(matches!(stranger.try_wait(), Ok(None)) && still.try_recv().is_err(), "a program that is not ours goes on");
        end_tree(stranger.id());
        still.recv_timeout(Duration::from_secs(5)).unwrap();
        let _ = stranger.wait();
    }

    #[test]
    fn what_a_program_left_behind_ends_too() {
        let (mut child, gone) = tree("start /b ping -n 60 127.0.0.1");
        until(|| matches!(child.try_wait(), Ok(Some(_))));
        assert!(gone.try_recv().is_err(), "ping goes on without its starter");
        assert!(ended(child.id()));
        gone.recv_timeout(Duration::from_secs(5)).expect("ping has ended");
    }

    #[test]
    fn a_number_used_twice_ends_no_stranger() {
        assert!(started_by(200, Some(100)));
        assert!(started_by(100, Some(100)));
        assert!(!started_by(99, Some(100)), "older than its parent: started by an earlier holder of the number");
        assert!(!started_by(200, None));
    }

    #[test]
    fn castle_itself_and_a_number_nobody_has_are_left_alone() {
        assert!(ended(std::process::id()));
        assert!(ended(0) && ended(4));
        assert!(ended(u32::MAX - 3));
    }
}
