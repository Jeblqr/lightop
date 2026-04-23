use crate::system::{ProcessInfo, SystemCollector};
use ratatui::widgets::TableState;
use std::collections::VecDeque;

pub struct App {
    pub collector: SystemCollector,
    pub processes: Vec<ProcessInfo>,
    pub show_gpu: bool,
    pub running: bool,
    pub table_state: TableState,
    pub show_detail: bool,
    pub detail_pid: Option<u32>,
    pub detail_cpu_history: VecDeque<f64>,
    pub detail_mem_history: VecDeque<f64>,
}

impl App {
    pub fn new() -> Self {
        let collector = SystemCollector::new(60);
        let show_gpu = collector.has_gpu();
        Self {
            collector,
            processes: Vec::new(),
            show_gpu,
            running: true,
            table_state: TableState::default(),
            show_detail: false,
            detail_pid: None,
            detail_cpu_history: VecDeque::with_capacity(60),
            detail_mem_history: VecDeque::with_capacity(60),
        }
    }

    pub fn refresh(&mut self) {
        self.collector.refresh();
        self.processes = self.collector.processes();
        if self.processes.is_empty() {
            self.table_state.select(None);
        } else {
            let idx = self.table_state.selected().unwrap_or(0);
            let new_idx = idx.min(self.processes.len() - 1);
            self.table_state.select(Some(new_idx));
        }

        // Update detail tracking
        if let Some(pid) = self.detail_pid {
            if let Some((cpu, mem)) = self.collector.process_stats_by_pid(pid) {
                self.detail_cpu_history.push_back(cpu);
                if self.detail_cpu_history.len() > 60 {
                    self.detail_cpu_history.pop_front();
                }
                self.detail_mem_history.push_back(mem);
                if self.detail_mem_history.len() > 60 {
                    self.detail_mem_history.pop_front();
                }
            } else {
                // Process died
                self.detail_pid = None;
            }
        }
    }

    pub fn next_process(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i >= self.processes.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn prev_process(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i == 0 {
                    0
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn toggle_detail(&mut self) {
        if self.show_detail {
            self.close_detail();
        } else if let Some(idx) = self.table_state.selected() {
            if let Some(p) = self.processes.get(idx) {
                self.detail_pid = Some(p.pid);
                self.detail_cpu_history.clear();
                self.detail_mem_history.clear();
                // Seed with current value
                self.detail_cpu_history.push_back(p.cpu_percent);
                self.detail_mem_history.push_back(p.mem_percent);
                self.show_detail = true;
            }
        }
    }

    pub fn close_detail(&mut self) {
        self.show_detail = false;
        self.detail_pid = None;
        self.detail_cpu_history.clear();
        self.detail_mem_history.clear();
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
