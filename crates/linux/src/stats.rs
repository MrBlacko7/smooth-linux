//! System stats for the bar islands, read from `/proc` and `statfs` — the Linux equivalent
//! of what the Windows build reads from its performance counters. Sampled every two
//! seconds, the same period the Windows bar uses for its load islands.

use std::fs;
use std::time::Instant;

/// CPU busy percent between two samples, from the aggregate `cpu` line of /proc/stat.
pub struct Cpu {
    prev: Option<(u64, u64)>, // (idle, total)
}

fn cpu_sample() -> Option<(u64, u64)> {
    let line = fs::read_to_string("/proc/stat").ok()?;
    let first = line.lines().next()?;
    let f: Vec<u64> = first
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if f.len() < 5 {
        return None;
    }
    let idle = f[3] + f.get(4).copied().unwrap_or(0); // idle + iowait
    let total: u64 = f.iter().sum();
    Some((idle, total))
}

impl Cpu {
    pub fn new() -> Self {
        Cpu { prev: cpu_sample() }
    }
    pub fn percent(&mut self) -> Option<f32> {
        let now = cpu_sample()?;
        let (p_idle, p_total) = self.prev?;
        self.prev = Some(now);
        let d_total = now.1.saturating_sub(p_total) as f32;
        let d_idle = now.0.saturating_sub(p_idle) as f32;
        if d_total <= 0.0 {
            return None;
        }
        Some(((d_total - d_idle) / d_total * 100.0).clamp(0.0, 100.0))
    }
}

/// Memory used percent, from MemTotal and MemAvailable.
pub fn mem_percent() -> Option<f32> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0.0f32;
    let mut avail = 0.0f32;
    for line in info.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.trim().trim_end_matches(" kB").parse().unwrap_or(0.0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest.trim().trim_end_matches(" kB").parse().unwrap_or(0.0);
        }
    }
    if total <= 0.0 {
        return None;
    }
    Some(((total - avail) / total * 100.0).clamp(0.0, 100.0))
}

/// Disk used percent of the filesystem holding `path`.
pub fn disk_percent(path: &str) -> Option<f32> {
    use std::ffi::CString;
    use std::mem::zeroed;
    let c_path = CString::new(path).ok()?;
    // SAFETY: statvfs takes a NUL-terminated path; the struct is initialised by the call.
    let mut st: libc::statvfs = unsafe { zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut st) };
    if rc != 0 || st.f_blocks == 0 {
        return None;
    }
    let used = st.f_blocks.saturating_sub(st.f_bfree + st.f_bavail);
    Some((used as f32 / st.f_blocks as f32 * 100.0).clamp(0.0, 100.0))
}

/// Network throughput in bytes per second, summed over every interface but loopback.
pub struct Net {
    prev: Option<(u64, u64, Instant)>, // (rx, tx, when)
}

fn net_sample() -> Option<(u64, u64)> {
    let data = fs::read_to_string("/proc/net/dev").ok()?;
    let mut rx = 0u64;
    let mut tx = 0u64;
    for line in data.lines().skip(2) {
        let (name, rest) = line.split_once(':')?;
        if name.trim() == "lo" {
            continue;
        }
        let f: Vec<&str> = rest.split_whitespace().collect();
        if f.len() < 9 {
            continue;
        }
        rx += f[0].parse().unwrap_or(0);
        tx += f[8].parse().unwrap_or(0);
    }
    Some((rx, tx))
}

impl Net {
    pub fn new() -> Self {
        Net {
            prev: net_sample().map(|(r, t)| (r, t, Instant::now())),
        }
    }
    /// (bytes down, bytes up) per second since the previous sample.
    pub fn rates(&mut self) -> Option<(f64, f64)> {
        let now = Instant::now();
        let (r, t) = net_sample()?;
        let (p_r, p_t, p_at) = self.prev?;
        self.prev = Some((r, t, now));
        let secs = now.duration_since(p_at).as_secs_f64();
        if secs <= 0.0 {
            return None;
        }
        Some((
            (r.saturating_sub(p_r)) as f64 / secs,
            (t.saturating_sub(p_t)) as f64 / secs,
        ))
    }
}

/// Memory in use, human-sized: `27.0 GB`, the way the screenshot's memory island says it.
pub fn mem_used_human() -> Option<String> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0.0f64;
    let mut avail = 0.0f64;
    for line in info.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.trim().trim_end_matches(" kB").parse().unwrap_or(0.0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest.trim().trim_end_matches(" kB").parse().unwrap_or(0.0);
        }
    }
    if total <= 0.0 {
        return None;
    }
    Some(human((total - avail) * 1024.0))
}

/// Free bytes of the filesystem holding `path`.
pub fn disk_free_bytes(path: &str) -> Option<u64> {
    use std::ffi::CString;
    use std::mem::zeroed;
    let c_path = CString::new(path).ok()?;
    // SAFETY: statvfs takes a NUL-terminated path; the struct is initialised by the call.
    let mut st: libc::statvfs = unsafe { zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut st) };
    if rc != 0 {
        return None;
    }
    Some(st.f_bavail.saturating_mul(st.f_frsize) as u64)
}

/// The disk island: `295 GB free`, the screenshot's words.
pub fn disk_free_human(path: &str) -> Option<String> {
    Some(format!("{} free", human(disk_free_bytes(path)? as f64)))
}

/// Human bytes: 1.2 K, 340 M, 2.1 G.
pub fn human(bytes: f64) -> String {
    if bytes < 1024.0 {
        format!("{bytes:.0} B")
    } else if bytes < 1024.0 * 1024.0 {
        format!("{:.0} K", bytes / 1024.0)
    } else if bytes < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} M", bytes / 1024.0 / 1024.0)
    } else {
        format!("{:.1} G", bytes / 1024.0 / 1024.0 / 1024.0)
    }
}