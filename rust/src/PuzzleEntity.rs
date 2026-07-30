#![allow(non_camel_case_types)]
#![allow(non_snake_case)]


use crate::EntityColor;
use std::fmt::Debug;

use enum_dispatch::enum_dispatch;

/*

A few variable names are underscored due to name conflicts.
Due to the ... interesting approach to class hierarchies, PuzzleEntity is now a class by itself, and IPuzzleEntity is the trait that replaces the original.
But the true wrapper is the EPuzzleEntity enum (union). Grids will store these and they will be used to distinguish instanceof's.
*/

// Interface to help sync up methods with other stuff
#[enum_dispatch]
pub trait IPuzzleEntity: Debug {
    fn init(&mut self) { }
    fn getregs(&self) -> (bool, u8, bool);
    fn setregs(&mut self, v: (bool, u8, bool));

    fn color(&self) -> EntityColor::Color { return EntityColor::Color::NIL; }
    fn isPath(&self) -> bool { return false; }
    fn hasLine(&self) -> u8 { return 0; }
    fn isBlocker(&self) -> bool { return false; }
    fn type_(&self) -> String { return String::from("IPuzzleEntity"); }
    fn disp(&self) -> String { return String::from("______"); }
    fn isActive(&self) -> bool { return false; }

    fn setPath(&mut self, v: bool);
    fn setLine(&mut self, v: u8);
    fn setBlocker(&mut self, v: bool);
    fn setActive(&mut self, v: bool);
}

// BEGIN PUZZLEENTITY STRUCT

#[derive(Debug, Clone)]
pub struct PuzzleEntity {
    pub color: EntityColor::Color,
    pub isPath: bool,
    pub hasLine: u8,
    pub isBlocker: bool,
    pub type_: String,
    pub disp: String,
    pub isActive: bool,
}

// Weird-ass default constructor

impl Default for PuzzleEntity {
    fn default() -> Self {
        Self {
            color: EntityColor::Color::NIL,
            isPath: false,
            hasLine: 0,
            isBlocker: false,
            type_: String::from("PuzzleEntity"),
            disp: String::from("OBJECT"),
            isActive: false,
        }
    }
}

impl IPuzzleEntity for PuzzleEntity {
    fn init(&mut self) { }

    fn getregs(&self) -> (bool, u8, bool) {
        return (self.isPath, self.hasLine, self.isBlocker);
    }

    fn setregs(&mut self, v: (bool, u8, bool)) {
        self.isPath = v.0;
        self.hasLine = v.1;
        self.isBlocker = v.2;
    }

    fn color(&self) -> EntityColor::Color { return self.color.clone(); }
    fn isPath(&self) -> bool { return self.isPath; }
    fn hasLine(&self) -> u8 { return self.hasLine; }
    fn isBlocker(&self) -> bool { return self.isBlocker; }
    fn type_(&self) -> String { return self.type_.clone(); }
    fn disp(&self) -> String { return self.disp.clone(); }
    fn isActive(&self) -> bool { return self.isActive; }

    fn setPath(&mut self, v: bool) { self.isPath = v; }
    fn setLine(&mut self, v: u8) { self.hasLine = v; }
    fn setBlocker(&mut self, v: bool) { self.isBlocker = v; }
    fn setActive(&mut self, v: bool) { self.isActive = v; }
}

impl PuzzleEntity {
    pub fn new() -> Self {
        return Self::default();
    }
}

// END PUZZLEENTITY STRUCT. ALL SYMBOLS AND WHATNOT MUST BE IMPLEMENTED USING THESE CHUNKS. (Most of this can be copied and pasted.)

// ENDPOINT

#[derive(Debug, Clone)]
pub struct Endpoint {
    pub color: EntityColor::Color,
    pub isPath: bool,
    pub hasLine: u8,
    pub isBlocker: bool,
    pub type_: String,
    pub disp: String,
    pub isActive: bool,

    pub isStart: bool,
}

impl Default for Endpoint {
    fn default() -> Self {
        Self {
            color: EntityColor::Color::NIL,
            isPath: true,
            hasLine: 0,
            isBlocker: false,
            type_: String::from("Endpoint"),
            disp: String::from("ENDPT_"),
            isActive: false,
            isStart: true,
        }
    }
}

impl IPuzzleEntity for Endpoint {
    fn init(&mut self) {
        if (self.isStart) {
            self.disp = String::from("START_");
        }
    }

    fn getregs(&self) -> (bool, u8, bool) {
        return (self.isPath, self.hasLine, self.isBlocker);
    }

    fn setregs(&mut self, v: (bool, u8, bool)) {
        self.isPath = v.0;
        self.hasLine = v.1;
        self.isBlocker = v.2;
    }

    fn color(&self) -> EntityColor::Color { return self.color.clone(); }
    fn isPath(&self) -> bool { return self.isPath; }
    fn hasLine(&self) -> u8 { return self.hasLine; }
    fn isBlocker(&self) -> bool { return self.isBlocker; }
    fn type_(&self) -> String { return self.type_.clone(); }
    fn disp(&self) -> String { return self.disp.clone(); }
    fn isActive(&self) -> bool { return self.isActive; }

    fn setPath(&mut self, v: bool) { self.isPath = v; }
    fn setLine(&mut self, v: u8) { self.hasLine = v; }
    fn setBlocker(&mut self, v: bool) { self.isBlocker = v; }
    fn setActive(&mut self, v: bool) { self.isActive = v; }
}

impl Endpoint {
    pub fn new() -> Self {
        return Self::default();
    }
}

// PATH DOT

#[derive(Debug, Clone)]
pub struct PathDot {
    pub color: EntityColor::Color,
    pub isPath: bool,
    pub hasLine: u8,
    pub isBlocker: bool,
    pub type_: String,
    pub disp: String,
    pub isActive: bool,

    pub restriction: u8,
}

impl Default for PathDot {
    fn default() -> Self {
        Self {
            color: EntityColor::Color::NIL,
            isPath: true,
            hasLine: 0,
            isBlocker: false,
            type_: String::from("PathDot"),
            disp: String::from("PATHDT"),
            isActive: false,
            restriction: 0,
        }
    }
}

impl IPuzzleEntity for PathDot {
    fn init(&mut self) {
        
    }

    fn getregs(&self) -> (bool, u8, bool) {
        return (self.isPath, self.hasLine, self.isBlocker);
    }

    fn setregs(&mut self, v: (bool, u8, bool)) {
        self.isPath = v.0;
        self.hasLine = v.1;
        self.isBlocker = v.2;
    }

    fn color(&self) -> EntityColor::Color { return self.color.clone(); }
    fn isPath(&self) -> bool { return self.isPath; }
    fn hasLine(&self) -> u8 { return self.hasLine; }
    fn isBlocker(&self) -> bool { return self.isBlocker; }
    fn type_(&self) -> String { return self.type_.clone(); }
    fn disp(&self) -> String { return self.disp.clone(); }
    fn isActive(&self) -> bool { return self.isActive; }

    fn setPath(&mut self, v: bool) { self.isPath = v; }
    fn setLine(&mut self, v: u8) { self.hasLine = v; }
    fn setBlocker(&mut self, v: bool) { self.isBlocker = v; }
    fn setActive(&mut self, v: bool) { self.isActive = v; }
}

impl PathDot {
    pub fn new() -> Self {
        return Self::default();
    }
}
