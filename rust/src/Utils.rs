#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::fmt;
use std::rc::Rc;
use std::collections::HashSet;


use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;
use crate::EPuzzleEntity::EPuzzleEntity;
use crate::Grid;

pub type point = (i32, i32);
pub type AABB = (point, point);

pub type pointSet = HashSet<point>;
