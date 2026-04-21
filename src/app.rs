use crate::system::{ProcessInfo, SystemCollector};
use ratatui::widgets::TableState;

pub struct App {
    pub collector: SystemCollector,
    pub processes: Vec<ProcessInfo>,
    pub show_gpu: bool,
    pub running: bool,
    pub table_state: TableState,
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
                    self.processes.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
