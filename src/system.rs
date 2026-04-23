use std::collections::VecDeque;
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::System;
#[cfg(not(target_os = "macos"))]
use sysinfo::Networks;

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_mb: u64,
    pub mem_percent: f64,
    pub run_time: Duration,
    pub user: String,
    pub cmd: String,
}

#[derive(Clone, Debug)]
pub struct GpuInfo {
    pub name: String,
    pub utilization: Option<f64>,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
}

pub struct SystemCollector {
    sys: System,
    #[cfg(not(target_os = "macos"))]
    networks: Networks,
    cpu_history: VecDeque<f64>,
    mem_history: VecDeque<f64>,
    core_histories: Vec<VecDeque<f64>>,
    gpu_history: VecDeque<f64>,
    net_rx_history: VecDeque<f64>,
    net_tx_history: VecDeque<f64>,
    gpu_info: Option<GpuInfo>,
    history_len: usize,
    last_refresh: Instant,
    last_net_rx: u64,
    last_net_tx: u64,
    last_net_refresh: Instant,
    net_rx_max: f64,
    net_tx_max: f64,
}

impl SystemCollector {
    pub fn new(history_len: usize) -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let cpu_count = sys.cpus().len();
        let gpu_info = detect_gpu();
        #[cfg(not(target_os = "macos"))]
        let networks = Networks::new_with_refreshed_list();
        let (last_net_rx, last_net_tx) = get_network_bytes();

        Self {
            sys,
            #[cfg(not(target_os = "macos"))]
            networks,
            cpu_history: VecDeque::with_capacity(history_len),
            mem_history: VecDeque::with_capacity(history_len),
            core_histories: vec![VecDeque::with_capacity(history_len); cpu_count],
            gpu_history: VecDeque::with_capacity(history_len),
            net_rx_history: VecDeque::with_capacity(history_len),
            net_tx_history: VecDeque::with_capacity(history_len),
            gpu_info,
            history_len,
            last_refresh: Instant::now(),
            last_net_rx,
            last_net_tx,
            last_net_refresh: Instant::now(),
            net_rx_max: 1.0,
            net_tx_max: 1.0,
        }
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let cpu_total = self.sys.global_cpu_usage() as f64;
        self.cpu_history.push_back(cpu_total);
        if self.cpu_history.len() > self.history_len {
            self.cpu_history.pop_front();
        }

        let mem_used = self.sys.used_memory();
        let mem_total = self.sys.total_memory();
        let mem_percent = if mem_total > 0 {
            (mem_used as f64 / mem_total as f64) * 100.0
        } else {
            0.0
        };
        self.mem_history.push_back(mem_percent);
        if self.mem_history.len() > self.history_len {
            self.mem_history.pop_front();
        }

        for (i, cpu) in self.sys.cpus().iter().enumerate() {
            if i < self.core_histories.len() {
                let usage = cpu.cpu_usage() as f64;
                self.core_histories[i].push_back(usage);
                if self.core_histories[i].len() > self.history_len {
                    self.core_histories[i].pop_front();
                }
            }
        }

        if let Some(ref mut gpu) = self.gpu_info {
            // For NVIDIA, try to update utilization quickly
            #[cfg(not(target_os = "macos"))]
            if let Some(new_util) = refresh_nvidia_utilization() {
                gpu.utilization = Some(new_util);
            }
            let util = gpu.utilization.unwrap_or(0.0);
            self.gpu_history.push_back(util);
            if self.gpu_history.len() > self.history_len {
                self.gpu_history.pop_front();
            }
        }

        // Network rates
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_net_refresh).as_secs_f64().max(0.001);

        let (rx, tx) = get_network_bytes();

        if self.last_net_refresh.elapsed() >= Duration::from_millis(100) {
            let rx_rate = if rx >= self.last_net_rx {
                (rx - self.last_net_rx) as f64 / elapsed
            } else {
                0.0
            };
            let tx_rate = if tx >= self.last_net_tx {
                (tx - self.last_net_tx) as f64 / elapsed
            } else {
                0.0
            };

            self.net_rx_history.push_back(rx_rate);
            if self.net_rx_history.len() > self.history_len {
                self.net_rx_history.pop_front();
            }
            self.net_tx_history.push_back(tx_rate);
            if self.net_tx_history.len() > self.history_len {
                self.net_tx_history.pop_front();
            }

            // dynamic max for smoother scaling
            let recent_rx_max = self
                .net_rx_history
                .iter()
                .copied()
                .fold(1.0f64, f64::max);
            let recent_tx_max = self
                .net_tx_history
                .iter()
                .copied()
                .fold(1.0f64, f64::max);
            self.net_rx_max = self.net_rx_max * 0.9 + recent_rx_max * 0.1;
            self.net_tx_max = self.net_tx_max * 0.9 + recent_tx_max * 0.1;
        }

        self.last_net_rx = rx;
        self.last_net_tx = tx;
        self.last_net_refresh = now;

        self.last_refresh = Instant::now();
    }

    pub fn cpu_total(&self) -> f64 {
        self.sys.global_cpu_usage() as f64
    }

    pub fn cpu_cores(&self) -> Vec<f64> {
        self.sys.cpus().iter().map(|c| c.cpu_usage() as f64).collect()
    }

    pub fn cpu_history(&self) -> &VecDeque<f64> {
        &self.cpu_history
    }

    pub fn memory(&self) -> (u64, u64, f64) {
        let used = self.sys.used_memory();
        let total = self.sys.total_memory();
        let percent = if total > 0 {
            (used as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        // sysinfo 0.33 returns bytes
        (used, total, percent)
    }

    pub fn mem_history(&self) -> &VecDeque<f64> {
        &self.mem_history
    }

    pub fn has_gpu(&self) -> bool {
        self.gpu_info.is_some()
    }

    pub fn gpu(&self) -> Option<&GpuInfo> {
        self.gpu_info.as_ref()
    }

    pub fn gpu_history(&self) -> &VecDeque<f64> {
        &self.gpu_history
    }

    pub fn net_rx_history(&self) -> &VecDeque<f64> {
        &self.net_rx_history
    }

    pub fn net_tx_history(&self) -> &VecDeque<f64> {
        &self.net_tx_history
    }

    pub fn net_rx_max(&self) -> f64 {
        self.net_rx_max.max(1.0)
    }

    pub fn net_tx_max(&self) -> f64 {
        self.net_tx_max.max(1.0)
    }

    pub fn process_stats_by_pid(&self, pid: u32) -> Option<(f64, f64)> {
        let pid = sysinfo::Pid::from_u32(pid);
        self.sys.process(pid).map(|p| {
            let cpu = p.cpu_usage() as f64;
            let mem_percent = if self.sys.total_memory() > 0 {
                (p.memory() as f64 / self.sys.total_memory() as f64) * 100.0
            } else {
                0.0
            };
            (cpu, mem_percent)
        })
    }

    pub fn processes(&self) -> Vec<ProcessInfo> {
        let mut list: Vec<ProcessInfo> = self
            .sys
            .processes()
            .values()
            .map(|p| {
                let pid = p.pid().as_u32();
                let name = p.name().to_string_lossy().to_string();
                let cpu_percent = p.cpu_usage() as f64;
                let mem_mb = p.memory() / 1024 / 1024;
                let mem_percent = if self.sys.total_memory() > 0 {
                    (p.memory() as f64 / self.sys.total_memory() as f64) * 100.0
                } else {
                    0.0
                };
                let run_time = Duration::from_secs(p.run_time());
                let user = p
                    .user_id()
                    .and_then(|uid| uid.to_string().parse::<u32>().ok())
                    .map(|uid| uid.to_string())
                    .unwrap_or_else(|| "-".to_string());
                let cmd = p.cmd().to_vec().join(std::ffi::OsStr::new(" "));
                let cmd = if cmd.is_empty() {
                    name.clone()
                } else {
                    cmd.to_string_lossy().to_string()
                };
                ProcessInfo {
                    pid,
                    name,
                    cpu_percent,
                    mem_mb,
                    mem_percent,
                    run_time,
                    user,
                    cmd,
                }
            })
            .filter(|p| p.cpu_percent > 0.01 || p.mem_mb > 1)
            .collect();

        list.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap());
        list.truncate(50);
        list
    }
}

fn detect_gpu() -> Option<GpuInfo> {
    // Try nvidia-smi first (cross-platform for NVIDIA GPUs)
    if let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 4 {
                    if let (Ok(util), Ok(mem_used), Ok(mem_total)) = (
                        parts[1].parse::<f64>(),
                        parts[2].parse::<u64>(),
                        parts[3].parse::<u64>(),
                    ) {
                        return Some(GpuInfo {
                            name: parts[0].to_string(),
                            utilization: Some(util),
                            mem_used_mb: mem_used,
                            mem_total_mb: mem_total,
                        });
                    }
                }
            }
        }
    }

    // macOS: try system_profiler for Apple Silicon / Intel iGPU
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("system_profiler")
            .args(["SPDisplaysDataType", "-json"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let mut name = "Apple GPU".to_string();
                let mut mem_total_mb = 0u64;
                let mut found = false;

                for line in stdout.lines() {
                    let line = line.trim();
                    if line.contains("_name") && line.contains(":") {
                        if let Some(idx) = line.find(':') {
                            let val = line[idx + 1..].trim().trim_matches(',').trim_matches('"');
                            if !val.is_empty() && !val.starts_with("SP") {
                                name = val.to_string();
                            }
                        }
                    }
                    if line.contains("vram") || line.contains("VRAM") {
                        if let Some(num) = extract_mb_from_line(line) {
                            mem_total_mb = num;
                            found = true;
                        }
                    }
                }

                if found {
                    return Some(GpuInfo {
                        name,
                        utilization: None, // Hard to get on macOS without privs
                        mem_used_mb: 0,
                        mem_total_mb,
                    });
                }
            }
        }
    }

    None
}

#[cfg(not(target_os = "macos"))]
fn refresh_nvidia_utilization() -> Option<f64> {
    if let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = stdout.lines().next() {
                if let Ok(util) = line.trim().parse::<f64>() {
                    return Some(util);
                }
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn refresh_nvidia_utilization() -> Option<f64> {
    None
}

#[cfg(target_os = "macos")]
fn extract_mb_from_line(line: &str) -> Option<u64> {
    let line = line.to_lowercase();
    if let Some(gb_idx) = line.find("gb") {
        let before = &line[..gb_idx];
        let num_str: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if let Ok(n) = num_str.parse::<f64>() {
            return Some((n * 1024.0) as u64);
        }
    }
    if let Some(mb_idx) = line.find("mb") {
        let before = &line[..mb_idx];
        let num_str: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if let Ok(n) = num_str.parse::<f64>() {
            return Some(n as u64);
        }
    }
    None
}

// ── Network helpers ───────────────────────────────────────────

fn get_network_bytes() -> (u64, u64) {
    #[cfg(target_os = "macos")]
    {
        get_network_bytes_macos()
    }
    #[cfg(not(target_os = "macos"))]
    {
        get_network_bytes_sysinfo()
    }
}

#[cfg(target_os = "macos")]
fn get_network_bytes_macos() -> (u64, u64) {
    // sysinfo on macOS often returns 0 for network counters; use netstat instead.
    if let Ok(output) = Command::new("netstat").args(["-ib", "-d"]).output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut rx = 0u64;
            let mut tx = 0u64;
            let mut seen = std::collections::HashSet::new();
            for line in stdout.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                // netstat -ib -d output columns:
                // Name  Mtu  Network  Address  Ipkts  Ierrs  Ibytes  Opkts  Oerrs  Obytes  Coll
                // Index: 0    1      2        3      4      5       6      7      8       9
                if parts.len() >= 10 {
                    let name = parts[0].trim_end_matches('*');
                    // Skip loopback and virtual tunnels to avoid double counting
                    if name.starts_with("lo")
                        || name.starts_with("utun")
                        || name.starts_with("gif")
                        || name.starts_with("stf")
                        || name.starts_with("anpi")
                        || name == "awdl0"
                        || name == "llw0"
                    {
                        continue;
                    }
                    // Only count each interface once (Link# row has the hardware counters)
                    if !line.contains("<Link#") {
                        continue;
                    }
                    if seen.contains(name) {
                        continue;
                    }
                    seen.insert(name.to_string());
                    if let (Ok(ib), Ok(ob)) = (parts[6].parse::<u64>(), parts[9].parse::<u64>()) {
                        rx += ib;
                        tx += ob;
                    }
                }
            }
            return (rx, tx);
        }
    }
    (0, 0)
}

#[cfg(not(target_os = "macos"))]
fn get_network_bytes_sysinfo() -> (u64, u64) {
    // Fallback: try sysinfo Networks. We create a temporary instance because
    // we can't easily borrow &mut self here in all call sites.
    let mut networks = Networks::new_with_refreshed_list();
    networks.refresh(true);
    networks
        .iter()
        .map(|(_, data)| (data.received(), data.transmitted()))
        .fold((0, 0), |(a, b), (c, d)| (a.saturating_add(c), b.saturating_add(d)))
}
