//! Type-safe Event Bus system for decoupled entity and scene communication.
//!
//! # Example
//! ```ignore
//! #[derive(Clone, Debug)]
//! pub struct ItemCollected { pub points: i64 }
//!
//! // Emit event
//! ctx.events.emit(ItemCollected { points: 100 });
//!
//! // Poll events
//! for event in ctx.events.poll::<ItemCollected>() {
//!     println!("Got {} points!", event.points);
//! }
//! ```
use std::any::{Any, TypeId};
use std::collections::{HashMap, HashSet};

/// Type-safe double-buffered event channel store.
///
/// Events emitted during a frame are immediately visible to `read()` / `poll()`
/// during that same frame and remain available through the next frame after
/// [`EventBus::advance_frame`] rotates the buffers. Unpolled events older than
/// one frame are dropped automatically so they never leak memory.
#[derive(Default)]
pub struct EventBus {
    current: HashMap<TypeId, Vec<Box<dyn Any>>>,
    previous: HashMap<TypeId, Vec<Box<dyn Any>>>,
    signals: HashSet<String>,
    previous_signals: HashSet<String>,
}

impl EventBus {
    /// Creates a new empty [`EventBus`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Emits a new event onto its corresponding type channel.
    pub fn emit<E: 'static + Send + Sync>(&mut self, event: E) {
        let type_id = TypeId::of::<E>();
        self.current
            .entry(type_id)
            .or_default()
            .push(Box::new(event));
    }

    /// Returns `true` if there are pending events of type `E` in the current or previous frame.
    pub fn has_events<E: 'static>(&self) -> bool {
        let type_id = TypeId::of::<E>();
        self.previous.get(&type_id).is_some_and(|v| !v.is_empty())
            || self.current.get(&type_id).is_some_and(|v| !v.is_empty())
    }

    /// Iterates over all events of type `E` from the previous and current frame **without** consuming them.
    /// Ideal when multiple systems need to react to the same event.
    pub fn read<E: 'static>(&self) -> impl Iterator<Item = &E> {
        let type_id = TypeId::of::<E>();
        let prev = self
            .previous
            .get(&type_id)
            .into_iter()
            .flat_map(|v| v.iter())
            .filter_map(|b| b.downcast_ref::<E>());
        let curr = self
            .current
            .get(&type_id)
            .into_iter()
            .flat_map(|v| v.iter())
            .filter_map(|b| b.downcast_ref::<E>());
        prev.chain(curr)
    }

    /// Drains and returns all pending events of type `E` (previous frame first, then current).
    pub fn poll<E: 'static>(&mut self) -> Vec<E> {
        let type_id = TypeId::of::<E>();
        let mut out = Vec::new();
        if let Some(vec) = self.previous.get_mut(&type_id) {
            out.extend(
                vec.drain(..)
                    .filter_map(|boxed| boxed.downcast::<E>().ok().map(|b| *b)),
            );
        }
        if let Some(vec) = self.current.get_mut(&type_id) {
            out.extend(
                vec.drain(..)
                    .filter_map(|boxed| boxed.downcast::<E>().ok().map(|b| *b)),
            );
        }
        out
    }

    /// Drains pending events of type `E` and executes `handler` for each event.
    pub fn subscribe<E: 'static, F: FnMut(E)>(&mut self, mut handler: F) {
        for event in self.poll::<E>() {
            handler(event);
        }
    }

    /// Emits a named string signal without carrying any data payload.
    pub fn emit_signal(&mut self, signal_name: impl Into<String>) {
        self.signals.insert(signal_name.into());
    }

    /// Returns `true` if `signal_name` was emitted, and consumes it from the pending signals set.
    pub fn poll_signal(&mut self, signal_name: &str) -> bool {
        let prev = self.previous_signals.remove(signal_name);
        let curr = self.signals.remove(signal_name);
        prev || curr
    }

    /// Returns `true` if `signal_name` is currently pending without consuming it.
    pub fn has_signal(&self, signal_name: &str) -> bool {
        self.previous_signals.contains(signal_name) || self.signals.contains(signal_name)
    }

    /// Rotates event buffers at the end of a frame: drops unpolled events from the
    /// previous frame and promotes the current frame's events to `previous`.
    /// Called automatically by [`Engine`](crate::engine::Engine).
    pub fn advance_frame(&mut self) {
        self.previous.clear();
        std::mem::swap(&mut self.previous, &mut self.current);
        self.previous_signals.clear();
        std::mem::swap(&mut self.previous_signals, &mut self.signals);
    }

    /// Clears all pending events across all event channels and signals.
    pub fn clear(&mut self) {
        self.current.clear();
        self.previous.clear();
        self.signals.clear();
        self.previous_signals.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct DamageEvent {
        amount: u32,
    }

    #[test]
    fn test_event_bus() {
        let mut bus = EventBus::new();
        assert!(!bus.has_events::<DamageEvent>());

        bus.emit(DamageEvent { amount: 25 });
        bus.emit(DamageEvent { amount: 50 });
        assert!(bus.has_events::<DamageEvent>());

        let events = bus.poll::<DamageEvent>();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].amount, 25);
        assert_eq!(events[1].amount, 50);

        assert!(!bus.has_events::<DamageEvent>());
    }

    #[test]
    fn test_named_signals() {
        let mut bus = EventBus::new();
        assert!(!bus.has_signal("login"));

        bus.emit_signal("login");
        assert!(bus.has_signal("login"));
        assert!(bus.poll_signal("login"));
        assert!(!bus.has_signal("login"));
    }
}
