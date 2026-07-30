#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::fmt;
use std::rc::Rc;

use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;

use enum_dispatch::enum_dispatch;


#[enum_dispatch(IPuzzleEntity)]
#[derive(Debug, Clone)]
pub enum EPuzzleEntity {
    PuzzleEntity(PuzzleEntity::PuzzleEntity),
    Endpoint(PuzzleEntity::Endpoint),
    PathDot(PuzzleEntity::PathDot),
}