//! Dense map keyed by sequentially allocated identifiers (`CardInstanceId`, `ObjectId`).
//!
//! A drop-in replacement for the `BTreeMap`s inside `GameState` (and the goldfish
//! simulation's definitions): iteration is in ascending key order and `Debug`, `PartialEq`
//! and serde behave exactly like a `BTreeMap`, so states, reports and hashes are unchanged.
//! Lookups index a `Vec` instead of walking a tree; the goldfish benchmark looks these maps up
//! (and clones them) after every transaction. Keys too large for the dense vector (only
//! possible in a hand-written serialized state) fall back to a `BTreeMap`; they are all larger
//! than every dense key, so ordering is preserved.
//!
//! By default values are copy-on-write (`Shared`: `Arc`, `Arc::make_mut` on mutable access):
//! cloning the map copies pointers, and only the entries a transaction actually mutates are
//! deep-copied. Small `Copy` values use `Inline` storage instead.

use std::{collections::BTreeMap, fmt, marker::PhantomData, ops::Index, sync::Arc};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub(crate) trait DenseKey: Copy + Ord {
    fn index(self) -> u64;
    fn from_index(index: u64) -> Self;
}

/// How an `IdMap` stores each value.
pub(crate) trait Cell<V>: Clone {
    fn wrap(value: V) -> Self;
    fn value(&self) -> &V;
    fn value_mut(&mut self) -> &mut V;
    fn unwrap(self) -> V;
}

/// Copy-on-write storage.
pub(crate) struct Shared<V>(Arc<V>);

impl<V> Clone for Shared<V> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<V: Clone> Cell<V> for Shared<V> {
    fn wrap(value: V) -> Self {
        Self(Arc::new(value))
    }
    fn value(&self) -> &V {
        &self.0
    }
    fn value_mut(&mut self) -> &mut V {
        Arc::make_mut(&mut self.0)
    }
    fn unwrap(self) -> V {
        Arc::unwrap_or_clone(self.0)
    }
}

/// Plain storage, for values cheaper to copy than to share.
#[derive(Clone)]
pub(crate) struct Inline<V>(V);

impl<V: Clone> Cell<V> for Inline<V> {
    fn wrap(value: V) -> Self {
        Self(value)
    }
    fn value(&self) -> &V {
        &self.0
    }
    fn value_mut(&mut self) -> &mut V {
        &mut self.0
    }
    fn unwrap(self) -> V {
        self.0
    }
}

const MAX_DENSE: u64 = 1 << 16;

pub(crate) struct IdMap<K, V, C = Shared<V>> {
    dense: Vec<Option<C>>,
    overflow: BTreeMap<K, C>,
    len: usize,
    value: PhantomData<fn() -> V>,
}

impl<K: Clone, V, C: Clone> Clone for IdMap<K, V, C> {
    fn clone(&self) -> Self {
        Self {
            dense: self.dense.clone(),
            overflow: self.overflow.clone(),
            len: self.len,
            value: PhantomData,
        }
    }
}

impl<K: DenseKey, V, C: Cell<V>> Default for IdMap<K, V, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: DenseKey, V, C: Cell<V>> IdMap<K, V, C> {
    pub(crate) const fn new() -> Self {
        Self {
            dense: Vec::new(),
            overflow: BTreeMap::new(),
            len: 0,
            value: PhantomData,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        let index = key.index();
        if index < MAX_DENSE {
            self.dense
                .get(index as usize)
                .and_then(Option::as_ref)
                .map(C::value)
        } else {
            self.overflow.get(key).map(C::value)
        }
    }

    pub(crate) fn contains_key(&self, key: &K) -> bool {
        let index = key.index();
        if index < MAX_DENSE {
            self.dense.get(index as usize).is_some_and(Option::is_some)
        } else {
            self.overflow.contains_key(key)
        }
    }

    /// Entries in ascending key order, like `BTreeMap::iter`.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (K, &V)> {
        self.dense
            .iter()
            .enumerate()
            .filter_map(|(index, value)| {
                value
                    .as_ref()
                    .map(|value| (K::from_index(index as u64), value.value()))
            })
            .chain(
                self.overflow
                    .iter()
                    .map(|(key, value)| (*key, value.value())),
            )
    }

    pub(crate) fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = key.index();
        let value = if index < MAX_DENSE {
            self.dense.get_mut(index as usize).and_then(Option::as_mut)
        } else {
            self.overflow.get_mut(key)
        };
        value.map(C::value_mut)
    }

    pub(crate) fn insert(&mut self, key: K, value: V) -> Option<V> {
        let index = key.index();
        let value = C::wrap(value);
        let previous = if index < MAX_DENSE {
            let slot = index as usize;
            if slot >= self.dense.len() {
                self.dense.resize_with(slot + 1, || None);
            }
            self.dense[slot].replace(value)
        } else {
            self.overflow.insert(key, value)
        };
        if previous.is_none() {
            self.len += 1;
        }
        previous.map(C::unwrap)
    }

    pub(crate) fn remove(&mut self, key: &K) -> Option<V> {
        let index = key.index();
        let removed = if index < MAX_DENSE {
            self.dense.get_mut(index as usize).and_then(Option::take)
        } else {
            self.overflow.remove(key)
        };
        if removed.is_some() {
            self.len -= 1;
        }
        removed.map(C::unwrap)
    }
}

impl<K: DenseKey, V, C: Cell<V>> FromIterator<(K, V)> for IdMap<K, V, C> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(entries: I) -> Self {
        let mut map = Self::new();
        for (key, value) in entries {
            map.insert(key, value);
        }
        map
    }
}

impl<K: DenseKey, V, C: Cell<V>> Index<&K> for IdMap<K, V, C> {
    type Output = V;

    fn index(&self, key: &K) -> &V {
        self.get(key).expect("key not present in IdMap")
    }
}

impl<K: DenseKey, V: PartialEq, C: Cell<V>> PartialEq for IdMap<K, V, C> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<K: DenseKey, V: Eq, C: Cell<V>> Eq for IdMap<K, V, C> {}

impl<K: DenseKey + fmt::Debug, V: fmt::Debug, C: Cell<V>> fmt::Debug for IdMap<K, V, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: DenseKey + Serialize, V: Serialize, C: Cell<V>> Serialize for IdMap<K, V, C> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.iter())
    }
}

impl<'de, K, V, C> Deserialize<'de> for IdMap<K, V, C>
where
    K: DenseKey + Deserialize<'de>,
    V: Deserialize<'de>,
    C: Cell<V>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(BTreeMap::<K, V>::deserialize(deserializer)?
            .into_iter()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    struct Key(u64);

    impl DenseKey for Key {
        fn index(self) -> u64 {
            self.0
        }
        fn from_index(index: u64) -> Self {
            Self(index)
        }
    }

    fn pairs() -> Vec<(Key, &'static str)> {
        vec![
            (Key(7), "seven"),
            (Key(u64::MAX), "max"),
            (Key(0), "zero"),
            (Key(MAX_DENSE), "first-overflow"),
            (Key(3), "three"),
        ]
    }

    #[test]
    fn id_map_matches_btree_map_order_debug_and_serde() {
        check_against_btree_map::<Shared<&'static str>>();
        check_against_btree_map::<Inline<&'static str>>();
    }

    fn check_against_btree_map<C: Cell<&'static str>>() {
        let mut map = IdMap::<Key, &'static str, C>::new();
        let mut reference = BTreeMap::new();
        for (key, value) in pairs() {
            assert_eq!(map.insert(key, value), reference.insert(key, value));
        }
        assert_eq!(
            map.insert(Key(3), "THREE"),
            reference.insert(Key(3), "THREE")
        );
        assert_eq!(map.remove(&Key(7)), reference.remove(&Key(7)));
        assert_eq!(map.remove(&Key(7)), reference.remove(&Key(7)));
        assert_eq!(map.len(), reference.len());
        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            reference.iter().map(|(k, v)| (*k, v)).collect::<Vec<_>>()
        );
        assert_eq!(format!("{map:?}"), format!("{reference:?}"));
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(json, serde_json::to_string(&reference).unwrap());
        let back: IdMap<Key, String> = serde_json::from_str(&json).unwrap();
        assert_eq!(back.len(), reference.len());
        assert_eq!(back.get(&Key(u64::MAX)).map(String::as_str), Some("max"));
        assert!(!back.contains_key(&Key(7)));
        assert_eq!(map[&Key(0)], "zero");

        let mut copy = map.clone();
        *copy.get_mut(&Key(0)).unwrap() = "changed";
        assert_eq!(map[&Key(0)], "zero");
        assert_eq!(copy[&Key(0)], "changed");
        assert_ne!(copy, map);
    }
}
