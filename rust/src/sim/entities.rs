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

/// Side of the squares [`Spots`] sorts by.
const SIDE: i32 = 24_000;

/// Who stands where, by squares, for a look round a place.
pub(super) struct Spots {
    half: i32,
    /// Squares per side.
    n: i32,
    /// Where each square begins in `all`, and the end.
    from: Vec<u32>,
    all: Vec<(EntityId, i32, i32)>,
}

impl Spots {
    pub(super) fn new<'a>(half: i32, of: impl Iterator<Item = &'a Entity>) -> Self {
        let of: Vec<(EntityId, i32, i32)> = of.map(|e| (e.id, e.x, e.z)).collect();
        let n = 2 * half / SIDE + 1;
        let mut s = Self { half, n, from: vec![0; (n * n) as usize + 1], all: vec![(0, 0, 0); of.len()] };
        for e in &of {
            let k = s.square(e.1, e.2);
            s.from[k + 1] += 1;
        }
        for k in 1..s.from.len() {
            s.from[k] += s.from[k - 1];
        }
        let mut next = s.from.clone();
        for e in of {
            let k = s.square(e.1, e.2);
            s.all[next[k] as usize] = e;
            next[k] += 1;
        }
        s
    }

    fn line(&self, v: i32) -> i32 {
        (v.saturating_add(self.half)).div_euclid(SIDE).clamp(0, self.n - 1)
    }

    fn square(&self, x: i32, z: i32) -> usize {
        (self.line(z) * self.n + self.line(x)) as usize
    }

    /// Everybody within `r` of a place, in no particular order.
    pub(super) fn within(&self, x: i32, z: i32, r: i64) -> impl Iterator<Item = &(EntityId, i32, i32)> {
        let reach = r.clamp(0, i64::from(i32::MAX)) as i32;
        let (x0, x1) = (self.line(x.saturating_sub(reach)), self.line(x.saturating_add(reach)));
        (self.line(z.saturating_sub(reach))..=self.line(z.saturating_add(reach)))
            .flat_map(move |row| &self.all[self.from[(row * self.n + x0) as usize] as usize..self.from[(row * self.n + x1) as usize + 1] as usize])
            .filter(move |s| super::distance_sq(x, z, s.1, s.2) <= r * r)
    }
}
