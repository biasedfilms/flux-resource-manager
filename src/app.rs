use std::cmp::Ordering;

use crate::{
    cli::Sort,
    metrics::{Capacity, History, ProcessRow, Snapshot},
};

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Processes,
    Cores,
    Volumes,
    Interfaces,
    System,
}

impl View {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Processes,
        Self::Cores,
        Self::Volumes,
        Self::Interfaces,
        Self::System,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Processes => "Processes",
            Self::Cores => "Cores",
            Self::Volumes => "Volumes",
            Self::Interfaces => "Interfaces",
            Self::System => "System",
        }
    }

    pub fn has_processes(self) -> bool {
        matches!(self, Self::Overview | Self::Processes)
    }
}

#[derive(Default)]
pub struct Histories {
    pub cpu: History<f32>,
    pub memory: History<f32>,
    pub received: History<f64>,
    pub sent: History<f64>,
}

struct SearchEdit {
    original_query: String,
    original_process: Option<(u32, u64)>,
}

pub struct App {
    pub sample: Snapshot,
    pub history: Histories,
    pub paused: bool,
    pub ready: bool,
    pub help: bool,
    pub view: View,
    pub visible: Vec<usize>,
    pub sort: Sort,
    pub descending: bool,
    pub process_offset: usize,
    pub process_page: usize,
    pub detail_offset: usize,
    pub detail_page: usize,
    pub detail_count: usize,
    selected: usize,
    selection_anchored: bool,
    query: String,
    edit: Option<SearchEdit>,
}

impl App {
    pub fn new(sort: Sort) -> Self {
        Self {
            sample: Snapshot::default(),
            history: Histories::default(),
            paused: false,
            ready: false,
            help: false,
            view: View::Overview,
            visible: Vec::new(),
            sort,
            descending: sort.descending(),
            selected: 0,
            selection_anchored: false,
            process_offset: 0,
            process_page: 1,
            detail_offset: 0,
            detail_page: 1,
            detail_count: 0,
            query: String::new(),
            edit: None,
        }
    }

    pub fn accept(&mut self, sample: Snapshot) {
        let selection = if self.selection_anchored {
            self.selected_process()
        } else {
            None
        };
        self.history.cpu.push(sample.cpu);
        self.history
            .memory
            .push(sample.memory.map(Capacity::percent));
        self.history.received.push(sample.network.received_rate);
        self.history.sent.push(sample.network.sent_rate);
        self.sample = sample;
        self.ready = true;
        self.rebuild_process_index(selection);
        self.selection_anchored |= self.visible.first().is_some_and(|&index| {
            self.sort != Sort::Cpu || self.sample.processes[index].cpu.is_some()
        });
    }

    pub fn cycle_view(&mut self, backwards: bool) {
        let index = self.view as usize;
        let count = View::ALL.len();
        self.view = View::ALL[(index + if backwards { count - 1 } else { 1 }) % count];
        self.detail_offset = 0;
    }

    pub fn cycle_sort(&mut self) {
        self.sort = self.sort.next();
        self.descending = self.sort.descending();
        self.rebuild_process_index(self.selected_process());
    }

    pub fn reverse_sort(&mut self) {
        self.descending = !self.descending;
        self.rebuild_process_index(self.selected_process());
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn searching(&self) -> bool {
        self.edit.is_some()
    }

    pub fn begin_search(&mut self) {
        if !self.view.has_processes() {
            self.view = View::Processes;
        }
        self.edit = Some(SearchEdit {
            original_query: self.query.clone(),
            original_process: self.selected_process(),
        });
    }

    pub fn set_query(&mut self, query: String) {
        if self.query != query {
            self.query = query;
            self.rebuild_process_index(self.selected_process());
        }
    }

    pub fn apply_search(&mut self) {
        self.edit = None;
    }

    pub fn cancel_search(&mut self) {
        if let Some(edit) = self.edit.take() {
            self.query = edit.original_query;
            self.rebuild_process_index(edit.original_process);
        }
    }

    pub fn navigate(&mut self, direction: isize, page: bool) {
        if self.view.has_processes() {
            let step = if page { self.process_page as isize } else { 1 };
            self.move_selection(direction * step, self.process_page);
        } else {
            let step = if page { self.detail_page as isize } else { 1 };
            self.detail_offset = self
                .detail_offset
                .saturating_add_signed(direction * step)
                .min(self.detail_count.saturating_sub(self.detail_page));
        }
    }

    pub fn move_selection(&mut self, delta: isize, page: usize) {
        self.selection_anchored |= !self.visible.is_empty();
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.visible.len().saturating_sub(1));
        self.fit_selection(page);
    }

    pub fn fit_selection(&mut self, page: usize) {
        self.process_page = page.max(1);
        let max_offset = self.visible.len().saturating_sub(self.process_page);
        let first_for_selection = (self.selected + 1).saturating_sub(self.process_page);
        self.process_offset = self
            .process_offset
            .max(first_for_selection)
            .min(self.selected)
            .min(max_offset);
    }

    pub fn fit_detail(&mut self, count: usize, page: usize) {
        self.detail_count = count;
        self.detail_page = page.max(1);
        self.detail_offset = self
            .detail_offset
            .min(count.saturating_sub(self.detail_page));
    }

    fn selected_process(&self) -> Option<(u32, u64)> {
        self.visible
            .get(self.selected)
            .map(|&idx| self.sample.processes[idx].identity())
    }

    pub fn selected_pid(&self) -> Option<u32> {
        self.selected_process().map(|(pid, _)| pid)
    }

    fn rebuild_process_index(&mut self, selection: Option<(u32, u64)>) {
        let rows = &self.sample.processes;
        let needle = self.query.trim().to_lowercase();
        let pid = needle.parse::<u32>().ok();
        self.visible.clear();
        self.visible
            .extend(rows.iter().enumerate().filter_map(|(index, row)| {
                (needle.is_empty() || Some(row.pid) == pid || row.folded_name.contains(&needle))
                    .then_some(index)
            }));
        self.visible.sort_unstable_by(|&left, &right| {
            compare(&rows[left], &rows[right], self.sort, self.descending)
        });
        self.selected = self
            .visible
            .iter()
            .position(|&idx| Some(rows[idx].identity()) == selection)
            .unwrap_or_else(|| self.selected.min(self.visible.len().saturating_sub(1)));
        self.fit_selection(self.process_page);
    }
}

fn compare(left: &ProcessRow, right: &ProcessRow, sort: Sort, descending: bool) -> Ordering {
    let ordered = match sort {
        Sort::Pid => direction(left.pid.cmp(&right.pid), descending),
        Sort::Name => direction(left.folded_name.cmp(&right.folded_name), descending),
        Sort::Cpu => optional_order(
            left.cpu.as_ref(),
            right.cpu.as_ref(),
            descending,
            f32::total_cmp,
        ),
        Sort::Memory => optional_order(
            left.memory.as_ref(),
            right.memory.as_ref(),
            descending,
            u64::cmp,
        ),
    };
    ordered.then_with(|| left.pid.cmp(&right.pid))
}

fn optional_order<T>(
    left: Option<&T>,
    right: Option<&T>,
    descending: bool,
    cmp: impl Fn(&T, &T) -> Ordering,
) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => direction(cmp(left, right), descending),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (None, None) => Ordering::Equal,
    }
}

fn direction(order: Ordering, descending: bool) -> Ordering {
    if descending { order.reverse() } else { order }
}
