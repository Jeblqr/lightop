use std::collections::VecDeque;
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::System;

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
    cpu_history: VecDeque<f64>,
    mem_history: VecDeque<f64>,
    core_histories: Vec<VecDeque<f64>>,
    gpu_history: VecDeque<f64>,
    gpu_info: Option<GpuInfo>,
    history_len: usize,
    last_refresh: Instant,
}

impl SystemCollector {
    pub fn new(history_len: usize) -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let cpu_count = sys.cpus().len();
        let gpu_info = detect_gpu();
        Self {
            sys,
            cpu_history: VecDeque::with_capacity(history_len),
            mem_history: VecDeque::with_capacity(history_len),
            core_histories: vec![VecDeque::with_capacity(history_len); cpu_count],
            gpu_history: VecDeque::with_capacity(history_len),
            gpu_info,
            history_len,
            last_refresh: Instant::now(),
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
