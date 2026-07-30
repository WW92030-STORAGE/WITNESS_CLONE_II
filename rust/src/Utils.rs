#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::hash::Hash;
use std::cmp;
use std::fmt;
use std::rc::Rc;
use std::collections::HashSet;
use std::collections::HashMap;
use std::collections::VecDeque;

use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;
use crate::EPuzzleEntity::EPuzzleEntity;
use crate::Grid;

pub type point = (i32, i32);
pub type AABB = (point, point);

pub type pointSet = HashSet<point>;
pub type pointVec = Vec<point>;
pub type pointQueue = VecDeque<point>;

pub const dx: [i32; 4] = [1, 0, -1, 0];
pub const dy: [i32; 4] = [0, 1, 0, -1];

pub fn contains(ab: AABB, p: point) -> bool{
    return !(p.0 < ab.0.0 || p.0 > ab.1.0 || p.1 < ab.0.1 || p.1 > ab.1.1);
}

// frequency table

pub fn push<T>(m: &mut HashMap<T, usize>, t: T) where T: Eq, T: Hash, T: Copy {
    if (!m.contains_key(&t)) {
        m.insert(t, 0);
    }
    if let Some(val) = m.get_mut(&t) {
        *val += 1;
    }
}

pub fn pop<T>(m: &mut HashMap<T, usize>, t: T) where T: Eq, T: Hash, T: Copy {
    if (!m.contains_key(&t)) {
        return;
    }
    if let Some(val) = m.get_mut(&t) {
        *val -= 1;
        if (*val <= 0) {
            m.remove(&t);
        }
    }
}

// use hashmap<K, set<V>> as classifier

pub fn append<K, V>(m: &mut HashMap<K, HashSet<V>>, k: K, v: V) where K: Eq, K: Hash, K: Copy, V: Eq, V: Hash, V: Copy {
    if (!m.contains_key(&k)) {
        m.insert(k, HashSet::<V>::new());
    }
    if let Some(thing) = m.get_mut(&k) {
        (*thing).insert(v);
    }
}

// point actions

pub fn add(a: point, b: point) -> point { 
    return (a.0 + b.0, a.1 + b.1);
}

pub fn inv(x: point) -> point {
    return (x.0 * -1, x.0 * -1);
}

pub fn sub(a: point, b: point) -> point {
    return (a.0 - b.0, a.1 - b.1);
}

pub fn rot(x: point) -> point {
    return (-1 * x.1, x.0);
}

pub fn makeInterval(p: point) -> point {
    if (p.0 < p.1) {
        return p;
    }
    return (p.1, p.0);
}

pub fn resetBB(boundingbox: AABB) -> AABB {
    let BL = (cmp::min(boundingbox.0.0, boundingbox.1.0), cmp::min(boundingbox.0.1, boundingbox.1.1));
    let TR = (cmp::max(boundingbox.0.0, boundingbox.1.0), cmp::max(boundingbox.0.1, boundingbox.1.1));
    return (BL, TR);
}

// from two intervals
pub fn makeAABB(a: point, b: point) -> AABB {
    let x = makeInterval(a);
    let y = makeInterval(b);
    return ((x.0, y.0), (x.1, y.1));
}

pub fn dims(x: AABB) -> point {
    return ((x.1.0 - x.0.0).abs() + 1, (x.1.1 - x.0.1).abs() + 1);
}

pub fn getX(x: AABB) -> point {
    return makeInterval((x.0.0, x.1.0));
}

pub fn getY(x: AABB) -> point {
    return makeInterval((x.0.1, x.1.1));
}