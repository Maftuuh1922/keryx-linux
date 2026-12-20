//! Pure state; no filesystem, commands, web, or caller-supplied resources.
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub const CAP: usize = 64;
pub type Item = (u32, String, String, String);
struct Entry {
    item: Item,
    live: bool,
    transient: bool,
    deadline: Option<Instant>,
}
#[derive(Default)]
pub struct State {
    rows: VecDeque<Entry>,
    cursor: u32,
    pub dnd: bool,
}
pub fn text(raw: &str, limit: usize) -> String {
    raw.chars()
        .take(limit)
        .filter_map(|c| match c {
            '\n' | '\r' | '\t' => Some(' '),
            '\u{061c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}' => None,
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}
impl State {
    fn next(&mut self) -> u32 {
        loop {
            self.cursor = self.cursor.wrapping_add(1).max(1);
            if !self.rows.iter().any(|e| e.item.0 == self.cursor) {
                return self.cursor;
            }
        }
    }
    pub fn add(
        &mut self,
        replace: u32,
        data: (&str, &str, &str),
        timeout: i32,
        transient: bool,
        now: Instant,
    ) -> (u32, Option<u32>) {
        let id = if replace != 0 { replace } else { self.next() };
        if let Some(i) = self.rows.iter().position(|e| e.item.0 == id) {
            self.rows.remove(i);
        }
        let evicted = if self.rows.len() == CAP {
            self.rows.pop_back().filter(|e| e.live).map(|e| e.item.0)
        } else {
            None
        };
        let deadline = match timeout {
            0 => None,
            n if n < 0 => Some(now + Duration::from_secs(5)),
            n => Some(now + Duration::from_millis(n as u64)),
        };
        self.rows.push_front(Entry {
            item: (id, text(data.0, 96), text(data.1, 192), text(data.2, 1024)),
            live: true,
            transient,
            deadline,
        });
        (id, evicted)
    }
    pub fn active(&self, id: u32) -> Vec<Item> {
        self.rows
            .iter()
            .find(|e| e.item.0 == id && e.live)
            .map(|e| e.item.clone())
            .into_iter()
            .collect()
    }
    pub fn recent(&self) -> Vec<Item> {
        self.rows
            .iter()
            .filter(|e| !e.transient)
            .map(|e| e.item.clone())
            .collect()
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.rows.iter().filter_map(|e| e.deadline).min()
    }
    pub fn expired(&mut self, now: Instant) -> Vec<u32> {
        let mut ids = Vec::new();
        for row in &mut self.rows {
            if row.deadline.is_some_and(|d| d <= now) {
                row.live = false;
                row.deadline = None;
                ids.push(row.item.0);
            }
        }
        self.rows.retain(|e| !e.transient || e.live);
        ids
    }
    pub fn close(&mut self, id: u32) -> bool {
        self.rows
            .iter()
            .position(|e| e.item.0 == id && e.live)
            .and_then(|i| self.rows.remove(i))
            .is_some()
    }
    pub fn clear(&mut self) -> Vec<u32> {
        self.rows
            .drain(..)
            .filter(|e| e.live)
            .map(|e| e.item.0)
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const D: (&str, &str, &str) = ("Calendar", "Stand-up", "At 9");
    #[test]
    fn bounded_and_newest_first() {
        let mut s = State::default();
        let now = Instant::now();
        for _ in 0..CAP {
            s.add(0, D, 0, false, now);
        }
        let (id, evicted) = s.add(0, D, -1, false, now);
        assert_eq!(evicted, Some(1));
        assert_eq!(s.recent().len(), CAP);
        assert_eq!(s.recent()[0].0, id);
    }
    #[test]
    fn replacement_updates_atomically() {
        let mut s = State::default();
        let now = Instant::now();
        let (id, _) = s.add(0, D, 0, false, now);
        let (new, _) = s.add(id, ("A", "B", "Updated"), 0, false, now);
        assert_eq!(new, id);
        assert_eq!(
            s.recent(),
            vec![(id, "A".into(), "B".into(), "Updated".into())]
        );
    }
    #[test]
    fn cancel_vs_expire() {
        let mut s = State::default();
        let now = Instant::now();
        let (a, _) = s.add(0, D, 100, false, now);
        let (b, _) = s.add(0, D, 0, false, now);
        assert_eq!(s.expired(now + Duration::from_millis(100)), vec![a]);
        assert!(!s.close(a));
        assert!(s.close(b));
        assert_eq!(s.recent().len(), 1);
        assert!(s.clear().is_empty());
    }
    #[test]
    fn transient_never_enters_history() {
        let mut s = State::default();
        let now = Instant::now();
        let (id, _) = s.add(0, D, 10, true, now);
        assert!(s.recent().is_empty());
        assert_eq!(s.expired(now + Duration::from_secs(1)), vec![id]);
        assert!(s.rows.is_empty());
    }
    #[test]
    fn identifiers_wrap_without_zero_or_collision() {
        let mut s = State::default();
        let now = Instant::now();
        s.add(1, D, 0, false, now);
        s.cursor = u32::MAX;
        assert_eq!(s.add(0, D, 0, false, now).0, 2);
    }
    #[test]
    fn clip_unicode_and_terminal_control() {
        assert_eq!(text("a\x1b\u{202e}b\n😀c", 6), "ab 😀");
        assert_eq!(text("🍉".repeat(5000).as_str(), 192).chars().count(), 192);
    }
}
