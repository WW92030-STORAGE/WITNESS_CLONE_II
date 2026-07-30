#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::fmt;
use std::rc::Rc;
use std::collections::HashMap;
use std::collections::HashSet;


use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;
use crate::EPuzzleEntity::EPuzzleEntity;
use crate::Grid;
use crate::Utils;

pub fn getViolationsNoRecursion(grid: &mut Grid::Grid) -> Utils::pointSet {
    let mut violations = Utils::pointSet::new();

    // Symbols that behave locally checkedhere

    // check dots

    for r in 0..grid.board.len() {
        for c in 0..grid.board[r].len() {
            match grid.board[r][c].clone() {
                EPuzzleEntity::PathDot(x) => {
                    println!("PathDot {} {} : {:?}", r, c, x);
                }
                _ => {}
            }
        }
    }


    return violations;
}

pub fn getViolations(grid: &mut Grid::Grid) -> Utils::pointSet {
    return getViolationsNoRecursion(grid);
}

pub fn Validate(grid: &mut Grid::Grid) -> bool {
    if (!grid.validatePath()) {
        return false;
    }
    return true;
}