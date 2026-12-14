//! Optional Windows working-set trimming for the current process.

use std::{
   mem::size_of,
   ptr,
   time::Duration,
};

/// How often the check runs. Trimming this often costs page faults when
/// Discord repaints, which is the price of holding the target under load.
const INTERVAL: Duration = Duration::from_secs(1);

/// Working-set threshold used when the process is in the foreground.
const LIMIT: usize = 20 * 1024 * 1024;

/// Starts the trimmer when the launcher asked for it
/// (`SUNBIRD_TRIM_MEMORY=1`).
pub fn start() {
   if std::env::var_os("SUNBIRD_TRIM_MEMORY").is_none() {
      return;
   }
   let spawned = std::thread::Builder::new()
      .name("sunbird-memory".to_owned())
      .spawn(run);
   match spawned {
      Ok(_) => log::info!("memory: trimming the working set above 20 MB"),
      Err(err) => log::warn!("memory: no trimmer: {err}"),
   }
}

fn run() {
   let process = std::process::id();
   loop {
      std::thread::sleep(INTERVAL);
      if !is_foreground(process) || working_set() > LIMIT {
         // SAFETY: the pseudo handle names this process; `EmptyWorkingSet`
         // pages out this process's own memory and nothing else.
         unsafe { EmptyWorkingSet(GetCurrentProcess()) };
      }
   }
}

fn working_set() -> usize {
   let mut counters = ProcessMemoryCounters {
      size: size_of::<ProcessMemoryCounters>() as u32,
      ..ProcessMemoryCounters::default()
   };
   // SAFETY: `counters` is a zeroed struct whose `size` is set, as the call
   // requires, and it stays alive for the write.
   let ok = unsafe {
      GetProcessMemoryInfo(
         GetCurrentProcess(),
         ptr::addr_of_mut!(counters),
         counters.size,
      )
   };
   if ok == 0 {
      0
   } else {
      counters.working_set as usize
   }
}

#[allow(dead_code)]
#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCounters {
   size:                      u32,
   page_faults:               u32,
   peak_working_set:          usize,
   working_set:               usize,
   quota_peak_paged:          usize,
   quota_paged:               usize,
   quota_peak_nonpaged:       usize,
   quota_nonpaged:            usize,
   pagefile:                  usize,
   peak_pagefile:             usize,
}

fn is_foreground(process: u32) -> bool {
   let mut owner = 0;
   // SAFETY: `GetForegroundWindow` returns a window handle or null, and
   // `GetWindowThreadProcessId` only writes through the pointer it is given.
   unsafe {
      GetWindowThreadProcessId(GetForegroundWindow(), ptr::addr_of_mut!(owner));
   }
   owner == process
}

#[link(name = "psapi")]
unsafe extern "system" {
   fn EmptyWorkingSet(process: *mut core::ffi::c_void) -> i32;
   fn GetProcessMemoryInfo(
      process: *mut core::ffi::c_void,
      counters: *mut ProcessMemoryCounters,
      size: u32,
   ) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
   fn GetForegroundWindow() -> isize;
   fn GetWindowThreadProcessId(window: isize, process: *mut u32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
   fn GetCurrentProcess() -> *mut core::ffi::c_void;
}
