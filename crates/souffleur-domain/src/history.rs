//! Multi-step undo/redo history stack.

use std::collections::VecDeque;

/// Default maximum undo steps retained in memory.
pub const DEFAULT_MAX_HISTORY: usize = 128;

#[derive(Clone, Debug)]
struct HistoryEntry<T> {
    label: String,
    snapshot: T,
}

/// Bounded multi-step undo/redo stack for [`DomainDocument`](crate::workspace::DomainDocument).
#[derive(Clone, Debug)]
pub struct UndoHistory<T: Clone> {
    max_steps: usize,
    undo_stack: VecDeque<HistoryEntry<T>>,
    redo_stack: Vec<HistoryEntry<T>>,
}

impl<T: Clone> UndoHistory<T> {
    /// Creates an empty undo/redo stack with capacity `max_steps` (minimum 1).
    pub fn new(max_steps: usize) -> Self {
        Self {
            max_steps: max_steps.max(1),
            undo_stack: VecDeque::with_capacity(max_steps.min(DEFAULT_MAX_HISTORY)),
            redo_stack: Vec::new(),
        }
    }

    /// Captures `current` before applying an edit and clears the redo stack.
    pub fn push_before_edit(&mut self, label: impl Into<String>, current: &T) {
        if self.undo_stack.len() >= self.max_steps {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(HistoryEntry {
            label: label.into(),
            snapshot: current.clone(),
        });
        self.redo_stack.clear();
    }

    /// Restores the previous snapshot, pushing `current` onto the redo stack.
    pub fn undo(&mut self, current: &T) -> Option<(String, T)> {
        let entry = self.undo_stack.pop_back()?;
        let label = entry.label.clone();
        self.redo_stack.push(HistoryEntry {
            label: entry.label,
            snapshot: current.clone(),
        });
        Some((label, entry.snapshot))
    }

    /// Re-applies the most recently undone snapshot, pushing `current` onto the undo stack.
    pub fn redo(&mut self, current: &T) -> Option<(String, T)> {
        let entry = self.redo_stack.pop()?;
        let label = entry.label.clone();
        if self.undo_stack.len() >= self.max_steps {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(HistoryEntry {
            label: entry.label,
            snapshot: current.clone(),
        });
        Some((label, entry.snapshot))
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

impl<T: Clone> Default for UndoHistory<T> {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_HISTORY)
    }
}
