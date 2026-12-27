//! Everything on the map, kept in the order of its numbers. Read like a
//! `BTreeMap`, but the rules run through all of it hundreds of times a tick
//! and look single ones up tens of thousands of times: so it is a plain list
//! with a table from number to place.

use super::{Entity, EntityId};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// Numbers from here on are searched for instead of tabled.
const TABLED: usize = 1 << 20;

#[derive(Clone, Debug, Default)]
pub struct Entities {
    ids: Vec<EntityId>,
    all: Vec<Box<Entity>>,
    /// By number: the place in the list plus one, 0 for none.
    at: Vec<u32>,
}

impl Entities {
    #[inline]
    fn place(&self, id: EntityId) -> Option<usize> {
        match self.at.get(id as usize) {
            Some(&i) => (i as usize).checked_sub(1),
            None if (id as usize) < TABLED => None,
            None => self.ids.binary_search(&id).ok(),
        }
    }

    /// The table again from place `i` on.
    fn table(&mut self, i: usize) {
        for (k, id) in self.ids.iter().enumerate().skip(i) {
            let id = *id as usize;
            if id >= TABLED {
                break;
            }
            if id >= self.at.len() {
                self.at.resize(id + 1, 0);
            }
            self.at[id] = k as u32 + 1;
        }
    }

    #[inline]
    pub fn get(&self, id: &EntityId) -> Option<&Entity> {
        self.place(*id).map(|i| &*self.all[i])
    }

    #[inline]
    pub fn get_mut(&mut self, id: &EntityId) -> Option<&mut Entity> {
        self.place(*id).map(|i| &mut *self.all[i])
    }

    #[inline]
    pub fn contains_key(&self, id: &EntityId) -> bool {
        self.place(*id).is_some()
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    #[inline]
    pub fn keys(&self) -> std::slice::Iter<'_, EntityId> {
        self.ids.iter()
    }

    #[inline]
    pub fn values(&self) -> Values<'_> {
        Values(self.all.iter())
    }

    #[inline]
    pub fn values_mut(&mut self) -> ValuesMut<'_> {
        ValuesMut(self.all.iter_mut())
    }

    #[inline]
    pub fn iter(&self) -> std::iter::Zip<std::slice::Iter<'_, EntityId>, Values<'_>> {
        self.ids.iter().zip(self.values())
    }

    pub fn insert(&mut self, id: EntityId, e: Entity) -> Option<Entity> {
        if let Some(i) = self.place(id) {
            return Some(std::mem::replace(&mut *self.all[i], e));
        }
        let i = self.ids.partition_point(|o| *o < id);
        self.ids.insert(i, id);
        self.all.insert(i, Box::new(e));
        self.table(i);
        None
    }

    pub fn remove(&mut self, id: &EntityId) -> Option<Entity> {
        let i = self.place(*id)?;
        if let Some(at) = self.at.get_mut(*id as usize) {
            *at = 0;
        }
        self.ids.remove(i);
        let e = self.all.remove(i);
        self.table(i);
        Some(*e)
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&EntityId, &mut Entity) -> bool) {
        let old = std::mem::take(self);
        for (id, mut e) in old.ids.into_iter().zip(old.all) {
            if keep(&id, &mut e) {
                self.insert(id, *e);
            }
        }
    }
}

#[derive(Clone)]
pub struct Values<'a>(std::slice::Iter<'a, Box<Entity>>);
pub struct ValuesMut<'a>(std::slice::IterMut<'a, Box<Entity>>);

macro_rules! run {
    ($name:ident, $item:ty) => {
        impl<'a> Iterator for $name<'a> {
            type Item = $item;

            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                self.0.next().map(|e| e as _)
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.0.size_hint()
            }
        }

        impl DoubleEndedIterator for $name<'_> {
            #[inline]
            fn next_back(&mut self) -> Option<Self::Item> {
                self.0.next_back().map(|e| e as _)
            }
        }

        impl ExactSizeIterator for $name<'_> {}
    };
}
run!(Values, &'a Entity);
run!(ValuesMut, &'a mut Entity);

impl FromIterator<(EntityId, Entity)> for Entities {
    fn from_iter<I: IntoIterator<Item = (EntityId, Entity)>>(list: I) -> Self {
        let mut all = Self::default();
        for (id, e) in list {
            all.insert(id, e);
        }
        all
    }
}

impl std::ops::Index<&EntityId> for Entities {
    type Output = Entity;

    #[inline]
    fn index(&self, id: &EntityId) -> &Entity {
        self.get(id).expect("no such unit or building")
    }
}

impl Serialize for Entities {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.iter())
    }
}

impl<'de> Deserialize<'de> for Entities {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(BTreeMap::<EntityId, Entity>::deserialize(d)?.into_iter().collect())
    }
}
