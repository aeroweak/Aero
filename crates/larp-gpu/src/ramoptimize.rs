//! One-time RAM clean-up when the game starts (on unless `LARP_RAM_OPTIMIZE_AT_START=0`).
//!
//! Empties the working sets of the other processes this user may touch, once, so Windows can
//! give that memory to the game. The game's own process is left alone: emptying it would make
//! it fault its pages back in while it runs. Without administrator rights, processes of other
//! users and of the system refuse the open and are passed over.

use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::ProcessStatus::{K32EmptyWorkingSet, K32EnumProcesses};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};

static DONE: AtomicBool = AtomicBool::new(false);

/// Runs the clean-up on its own thread, the first time only (called from `host::sweep`).
pub(crate) fn once() {
    if DONE.load(Ordering::Relaxed) || DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    if !parse_enabled(std::env::var("LARP_RAM_OPTIMIZE_AT_START").ok().as_deref()) {
        return;
    }
    let _ = std::thread::Builder::new().name("larp-ramoptimize".into()).spawn(run);
}

fn parse_enabled(raw: Option<&str>) -> bool {
    raw.map(str::trim)
        .is_none_or(|v| !["0", "off", "false", "no"].iter().any(|off| v.eq_ignore_ascii_case(off)))
}

fn available_ram_mb() -> u64 {
    let mut mem = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    // SAFETY: `dwLength` holds the struct's size.
    if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 {
        mem.ullAvailPhys >> 20
    } else {
        0
    }
}

fn run() {
    let before = available_ram_mb();
    let mut ids = vec![0u32; 8192];
    let mut bytes = 0u32;
    // SAFETY: the buffer's size in bytes is passed with it.
    if unsafe { K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * size_of::<u32>()) as u32, &mut bytes) } == 0 {
        tracing::warn!("RAM clean-up: the process list could not be read");
        return;
    }
    // SAFETY: plain call.
    let own = unsafe { GetCurrentProcessId() };
    let mut emptied = 0u32;
    for &id in ids.iter().take(bytes as usize / size_of::<u32>()) {
        if id == 0 || id == own {
            continue;
        }
        // SAFETY: a refused open gives a null handle; a handle opened is closed below.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, 0, id);
            if process.is_null() {
                continue;
            }
            if K32EmptyWorkingSet(process) != 0 {
                emptied += 1;
            }
            CloseHandle(process);
        }
    }
    tracing::info!(
        emptied,
        available_before_mb = before,
        available_after_mb = available_ram_mb(),
        "RAM clean-up at start done (LARP_RAM_OPTIMIZE_AT_START)"
    );
}
