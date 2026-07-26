use sysinfo::{Pid, ProcessesToUpdate, System};

const DBD_PROCESS_NAMES: [&str; 2] = [
    "DeadByDaylight-Win64-Shipping.exe",
    "DeadByDaylight-EGS-Shipping.exe",
];

pub fn dbd_pid(system: &mut System) -> Option<Pid> {
    system.refresh_processes(ProcessesToUpdate::All, true);
    system.processes().values().find_map(|p| {
        let name = p.name().to_string_lossy();
        if DBD_PROCESS_NAMES.iter().any(|n| name.eq_ignore_ascii_case(n)) {
            Some(p.pid())
        } else {
            None
        }
    })
}
