//! Generational arena ([`Pool<T>`]) and typed entity handle ([`Handle<T>`]).
//!
//! Provides O(1) insertion, removal, and lookup for dynamic game objects (enemies,
//! projectiles, minions, popups, pickups, etc.) without `Box<dyn Object>`, downcasting,
//! or borrow-checker conflicts when two entities interact.
//!
//! # Example
//! ```rust
//! use rusted_engine::pool::{Handle, Pool};
//!
//! struct Enemy { hp: i32 }
//!
//! let mut enemies = Pool::new();
//! let a: Handle<Enemy> = enemies.insert(Enemy { hp: 100 });
//! let b: Handle<Enemy> = enemies.insert(Enemy { hp: 80 });
//!
//! // Safely mutate two distinct entities at the same time (e.g. collision/damage):
//! if let Some((ea, eb)) = enemies.get_pair_mut(a, b) {
//!     ea.hp -= 10;
//!     eb.hp -= 20;
//! }
//!
//! enemies.remove(a);
//! assert!(enemies.get(a).is_none()); // Stale handle is safely rejected.
//! ```

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};

/// Lightweight copyable handle pointing to a value of type `T` inside a [`Pool<T>`].
///
/// Tracks a slot index and generation counter so stale handles from removed entities
/// cannot accidentally alias newly inserted entities occupying the same slot.
pub struct Handle<T> {
    index: u32,
    generation: u32,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Handle<T> {
    /// Creates a handle from raw slot index and generation (primarily for serialization or debugging).
    #[inline]
    pub const fn from_raw(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation,
            _marker: PhantomData,
        }
    }

    /// Returns the slot index inside the pool.
    #[inline]
    pub const fn index(self) -> u32 {
        self.index
    }

    /// Returns the slot generation counter.
    #[inline]
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

impl<T> Copy for Handle<T> {}

impl<T> Clone for Handle<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for Handle<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.generation == other.generation
    }
}

impl<T> Eq for Handle<T> {}

impl<T> Hash for Handle<T> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.index.hash(state);
        self.generation.hash(state);
    }
}

impl<T> PartialOrd for Handle<T> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Handle<T> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        (self.index, self.generation).cmp(&(other.index, other.generation))
    }
}

impl<T> fmt::Debug for Handle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Handle")
            .field("index", &self.index)
            .field("generation", &self.generation)
            .finish()
    }
}

struct Entry<T> {
    generation: u32,
    value: Option<T>,
}

/// Generational arena storing values of type `T` indexed by [`Handle<T>`].
///
/// Works for any game genre — clickers, MOBAs, platformers, roguelikes, RTS, etc.
pub struct Pool<T> {
    entries: Vec<Entry<T>>,
    free_list: Vec<u32>,
    len: usize,
}

impl<T> Pool<T> {
    /// Creates a new empty [`Pool`].
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            free_list: Vec::new(),
            len: 0,
        }
    }

    /// Creates a new [`Pool`] pre-allocated for at least `capacity` items.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity),
            free_list: Vec::new(),
            len: 0,
        }
    }

    /// Inserts `value` into the pool and returns its unique [`Handle<T>`].
    pub fn insert(&mut self, value: T) -> Handle<T> {
        self.len += 1;
        if let Some(index) = self.free_list.pop() {
            let entry = &mut self.entries[index as usize];
            debug_assert!(entry.value.is_none());
            entry.value = Some(value);
            Handle::from_raw(index, entry.generation)
        } else {
            let index = self.entries.len();
            assert!(
                index < u32::MAX as usize,
                "Pool exceeded maximum capacity of u32::MAX entries"
            );
            self.entries.push(Entry {
                generation: 0,
                value: Some(value),
            });
            Handle::from_raw(index as u32, 0)
        }
    }

    /// Removes the item referenced by `handle` and returns it, or `None` if stale/missing.
    pub fn remove(&mut self, handle: Handle<T>) -> Option<T> {
        let entry = self.entries.get_mut(handle.index as usize)?;
        if entry.generation != handle.generation || entry.value.is_none() {
            return None;
        }
        entry.generation = entry.generation.wrapping_add(1);
        self.len -= 1;
        self.free_list.push(handle.index);
        entry.value.take()
    }

    /// Returns a shared reference to the item for `handle`, or `None` if stale/missing.
    #[inline]
    pub fn get(&self, handle: Handle<T>) -> Option<&T> {
        let entry = self.entries.get(handle.index as usize)?;
        if entry.generation == handle.generation {
            entry.value.as_ref()
        } else {
            None
        }
    }

    /// Returns a mutable reference to the item for `handle`, or `None` if stale/missing.
    #[inline]
    pub fn get_mut(&mut self, handle: Handle<T>) -> Option<&mut T> {
        let entry = self.entries.get_mut(handle.index as usize)?;
        if entry.generation == handle.generation {
            entry.value.as_mut()
        } else {
            None
        }
    }

    /// Safely borrows two **distinct** items mutably at the same time (useful for collisions/combat).
    ///
    /// Returns `None` if `a == b`, or if either handle is stale/missing.
    pub fn get_pair_mut(&mut self, a: Handle<T>, b: Handle<T>) -> Option<(&mut T, &mut T)> {
        if a.index == b.index {
            return None;
        }
        let (first, second) = if a.index < b.index {
            let (left, right) = self.entries.split_at_mut(b.index as usize);
            (&mut left[a.index as usize], &mut right[0])
        } else {
            let (left, right) = self.entries.split_at_mut(a.index as usize);
            (&mut right[0], &mut left[b.index as usize])
        };
        if first.generation != a.generation || second.generation != b.generation {
            return None;
        }
        match (first.value.as_mut(), second.value.as_mut()) {
            (Some(va), Some(vb)) => Some((va, vb)),
            _ => None,
        }
    }

    /// Returns `true` if `handle` points to a currently live item in this pool.
    #[inline]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        self.get(handle).is_some()
    }

    /// Returns the number of live items in the pool.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the pool contains no live items.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Removes all items while advancing generations so previously issued handles remain invalid.
    pub fn clear(&mut self) {
        self.free_list.clear();
        for (idx, entry) in self.entries.iter_mut().enumerate() {
            if entry.value.take().is_some() {
                entry.generation = entry.generation.wrapping_add(1);
            }
            self.free_list.push(idx as u32);
        }
        self.len = 0;
    }

    /// Retains only items for which `predicate(handle, &mut item)` returns `true`.
    pub fn retain<F: FnMut(Handle<T>, &mut T) -> bool>(&mut self, mut predicate: F) {
        for (idx, entry) in self.entries.iter_mut().enumerate() {
            if let Some(ref mut val) = entry.value {
                let handle = Handle::from_raw(idx as u32, entry.generation);
                if !predicate(handle, val) {
                    entry.value = None;
                    entry.generation = entry.generation.wrapping_add(1);
                    self.free_list.push(idx as u32);
                    self.len -= 1;
                }
            }
        }
    }

    /// Iterates over all live `(Handle<T>, &T)` pairs.
    pub fn iter(&self) -> impl Iterator<Item = (Handle<T>, &T)> {
        self.entries.iter().enumerate().filter_map(|(idx, entry)| {
            entry
                .value
                .as_ref()
                .map(|val| (Handle::from_raw(idx as u32, entry.generation), val))
        })
    }

    /// Iterates over all live `(Handle<T>, &mut T)` pairs.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Handle<T>, &mut T)> {
        self.entries
            .iter_mut()
            .enumerate()
            .filter_map(|(idx, entry)| {
                let generation = entry.generation;
                entry
                    .value
                    .as_mut()
                    .map(|val| (Handle::from_raw(idx as u32, generation), val))
            })
    }

    /// Iterates over all live `&T` values.
    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.entries.iter().filter_map(|entry| entry.value.as_ref())
    }

    /// Iterates over all live `&mut T` values.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.entries
            .iter_mut()
            .filter_map(|entry| entry.value.as_mut())
    }

    /// Collects all currently live handles into a `Vec`.
    /// Useful when iterating while inserting/removing inside the loop.
    pub fn handles(&self) -> Vec<Handle<T>> {
        self.iter().map(|(h, _)| h).collect()
    }
}

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Index<Handle<T>> for Pool<T> {
    type Output = T;

    fn index(&self, handle: Handle<T>) -> &Self::Output {
        self.get(handle).expect("Stale or invalid Handle<T>")
    }
}

impl<T> IndexMut<Handle<T>> for Pool<T> {
    fn index_mut(&mut self, handle: Handle<T>) -> &mut Self::Output {
        self.get_mut(handle).expect("Stale or invalid Handle<T>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct Unit {
        hp: i32,
    }

    #[test]
    fn insert_get_remove_and_stale_handle() {
        let mut pool = Pool::new();
        let h1 = pool.insert(Unit { hp: 100 });
        assert_eq!(pool.len(), 1);
        assert_eq!(pool.get(h1), Some(&Unit { hp: 100 }));

        let removed = pool.remove(h1);
        assert_eq!(removed, Some(Unit { hp: 100 }));
        assert_eq!(pool.len(), 0);
        assert!(pool.get(h1).is_none());
        assert!(pool.remove(h1).is_none());

        // Slot reused with bumped generation
        let h2 = pool.insert(Unit { hp: 50 });
        assert_eq!(h1.index(), h2.index());
        assert_ne!(h1.generation(), h2.generation());
        assert!(pool.get(h1).is_none());
        assert_eq!(pool.get(h2), Some(&Unit { hp: 50 }));
    }

    #[test]
    fn get_pair_mut_works_and_rejects_same_handle() {
        let mut pool = Pool::new();
        let a = pool.insert(Unit { hp: 100 });
        let b = pool.insert(Unit { hp: 80 });

        assert!(pool.get_pair_mut(a, a).is_none());

        let (ua, ub) = pool.get_pair_mut(a, b).unwrap();
        ua.hp -= 15;
        ub.hp -= 25;

        assert_eq!(pool[a].hp, 85);
        assert_eq!(pool[b].hp, 55);
    }

    #[test]
    fn retain_and_clear_invalidate_handles() {
        let mut pool = Pool::new();
        let a = pool.insert(Unit { hp: 0 });
        let b = pool.insert(Unit { hp: 40 });

        pool.retain(|_, u| u.hp > 0);
        assert_eq!(pool.len(), 1);
        assert!(!pool.contains(a));
        assert!(pool.contains(b));

        pool.clear();
        assert!(pool.is_empty());
        assert!(!pool.contains(b));
    }
}
