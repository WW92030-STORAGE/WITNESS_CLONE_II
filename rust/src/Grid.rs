#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::fmt;
use std::rc::Rc;

use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;
use crate::EPuzzleEntity::EPuzzleEntity;

#[derive(Debug)]
pub struct Grid {
    pub R: usize,
    pub C: usize,
    pub board: Vec<Vec<EPuzzleEntity>>
}

impl Grid {
    pub fn new(r: usize, c: usize) -> Self {
        Self {
            R: r,
            C: c,
            board: vec![vec![EPuzzleEntity::from(PuzzleEntity::PuzzleEntity::new()); c]; r],
        }
    }

    pub fn set(&mut self, r: usize, c: usize, obj: &EPuzzleEntity) {
        self.board[r][c] = obj.clone();
    }

    pub fn validatePath(&self) -> bool {
        return true;
    }

    pub fn disp(&self) -> String {
        let RR = self.R;
        let CC = self.C;
        let mut value = format!("Grid[{RR}, {CC}]");

        for r in 0..self.board.len() {
            let mut row = String::from("\n");
            for c in 0..self.board[r].len() {
                let mut delim = '.';
                if (self.board[r][c].hasLine() != 0) {
                    let x = self.board[r][c].hasLine();
                    delim = match x {
                        1 => '#',
                        2 => '@',
                        3 => '$',
                        4 => '%',
                        _ => '#'
                    };
                }
                else if (self.board[r][c].isPath()) {
                    delim = '+';
                }
                row.push(delim);
                row.push_str(&(self.board[r][c].disp()));
                row.push(delim);
                row.push_str(" ");
            }
            value.push_str(&(row));
        }

        return value;
    }
}