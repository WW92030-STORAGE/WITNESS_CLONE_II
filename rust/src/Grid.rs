#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::fmt;
use std::rc::Rc;
use std::mem;

use crate::EntityColor;
use crate::PuzzleEntity;
use PuzzleEntity::IPuzzleEntity;
use crate::EPuzzleEntity::EPuzzleEntity;
use crate::Utils;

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

    pub fn inBounds(&self, x: i32, y: i32) -> bool {
        if (x < 0 || y < 0 || x >= (self.R as i32) || y >= (self.C as i32)) {
            return false;
        }
        return true;
    }

    pub fn inBoundsP(&self, p: Utils::point) -> bool {
        return self.inBounds(p.0, p.1);
    }

    // isPathable is virtual
    pub fn isPathable(&self, x: i32, y: i32) -> bool {
        if (!self.inBounds(x, y)) {
            return false;
        }

        let p = self.board[x as usize][y as usize].clone();
        return (p.isPath()) && (!p.isBlocker()) && (0 != p.hasLine());
    }

    pub fn isPathableP(&self, p: Utils::point) -> bool {
        return self.isPathable(p.0, p.1);
    }

    pub fn get(&self, x: i32, y: i32) -> Option<EPuzzleEntity> {
        if (!self.inBounds(x, y)) {
            return None;
        }
        return Some(self.board[x as usize][y as usize].clone());
    }

    pub fn getP(&self, p: Utils::point) -> Option<EPuzzleEntity> {
        return self.get(p.0, p.1);
    }

    pub fn getColor(&self, x: i32, y: i32) -> EntityColor::Color {
        return match self.get(x, y) {
            Some(p) => p.color(),
            None => EntityColor::Color::NIL,
        }
    }

    pub fn getColorP(&self, p: Utils::point) -> EntityColor::Color {
        return self.getColor(p.0, p.1);
    }

    // getNeighbors is virtual

    pub fn getNeighbors(&self, p: Utils::point, i: i32) -> Utils::pointSet {
        let mut res = Utils::pointSet::new();
        for d in 0..4 {
            let next = (p.0 + Utils::dx[d], p.1 + Utils::dy[d]);
            if (!self.inBoundsP(next)) {
                continue;
            }
            res.insert(next);
        }

        return res;
    }

    pub fn reset(&mut self, r: usize, c: usize) {
        self.board[r][c] = EPuzzleEntity::from(PuzzleEntity::PuzzleEntity::new());
    }

    pub fn set(&mut self, r: usize, c: usize, p: &EPuzzleEntity) {
        self.board[r][c] = p.clone();
    }

    pub fn setP(&mut self, p: Utils::point, o: &EPuzzleEntity) {
        self.set(p.0 as usize, p.1 as usize, o);
    }

    pub fn clearAllPaths(&mut self) {
        for r in 0..self.R {
            for c in 0..self.C {
                if ((r & 1 != 0) && (c & 1 != 0)) {
                    continue;
                }
                match &self.board[r][c] {
                    EPuzzleEntity::Endpoint(p) => { continue; }
                    _ => { self.reset(r, c); }
                }
            }
        }
    }

    pub fn defaultPaths(&mut self) {
        for r in 0..self.R {
            for c in 0..self.C {
                if ((r & 1 != 0) && (c & 1 != 0)) {
                    continue;
                }
                self.board[r][c].setPath(true);
            }
        }
    }

    pub fn defaultDiagonal(&mut self) {
        let mut ss = PuzzleEntity::Endpoint{ isStart: true, ..PuzzleEntity::Endpoint::default() };
        ss.init();
        let se = EPuzzleEntity::Endpoint(ss);
        self.set(0, 0, &se);

        let mut ee = PuzzleEntity::Endpoint{ isStart: false, ..PuzzleEntity::Endpoint::default() };
        ee.init();
        let es = EPuzzleEntity::Endpoint(ee);
        self.set(self.R - 1, self.C - 1, &es);

        self.defaultPaths();
    }

    pub fn setPath(&mut self, x: i32, y: i32, z: bool) {
        if (self.inBounds(x, y)) {
            self.board[x as usize][y as usize].setPath(z);
        }
    }

    pub fn setPathP(&mut self, p: Utils::point, z: bool) {
        self.setPath(p.0, p.1, z);
    }

    // Only this setLine is virtual
    pub fn setLine(&mut self, x: i32, y: i32, z: u8) {
        if (self.inBounds(x, y)) {
            self.board[x as usize][y as usize].setLine(z);
        }
    }

    pub fn setLineP(&mut self, p: Utils::point, z: u8) {
        self.setLine(p.0, p.1, z);
    }

    pub fn setBlocker(&mut self, x: i32, y: i32, z: bool) {
        if (self.inBounds(x, y)) {
            self.board[x as usize][y as usize].setBlocker(z);
        }
    }

    pub fn setBlockerP(&mut self, p: Utils::point, z: bool) {
        self.setBlocker(p.0, p.1, z);
    }

    // This drawLine is virtual
    pub fn drawLine(&mut self, a1: i32, b1: i32, a2: i32, b2: i32, index: u8) {
        let mut x1 = a1;
        let mut x2 = a2;
        let mut y1 = b1;
        let mut y2 = b2;

        if ((x1 != x2) && (y1 != y2)) {
            return;
        }
        if (x1 > x2) {
            std::mem::swap(&mut x1, &mut x2);
        }
        if (y1 > y2) {
            std::mem::swap(&mut y1, &mut y2);
        }

        

        for i in x1..(x2 + 1) {
            for j in y1..(y2 + 1) {
                self.setLine(i, j, index);
            }
        }
    }

    pub fn drawLineP(&mut self, p1: Utils::point, p2: Utils::point, index: u8) {
        self.drawLine(p1.0, p1.1, p2.0, p2.1, index);
    }

    // virtual
    pub fn drawPath(&mut self, path: Utils::pointVec, index: u8) {
        for i in 0..path.len() - 1 {
            self.drawLineP(path[i], path[i + 1], index);
        }
    }

    // virtual
    pub fn clearLine(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        self.drawLine(x1, y1, x2, y2, 0);
    }

    // virtual
    pub fn clearAllLines(&mut self) {
        for r in 0..self.R {
            for c in 0..self.C {
                self.setLine(r as i32, c as i32, 0);
            }
        }
    }

    // validation

    pub fn getSingleLine(&self, p: Utils::point) -> Utils::pointSet {
        let mut res = Utils::pointSet::new();

        let lineColor = match self.getP(p) {
            Some(x) => x.hasLine(),
            None => 0,
        };
        if (lineColor == 0) {
            return res;
        }

        for r in 0..self.R {
            for c in 0..self.C {
                if (self.board[r][c].hasLine() == lineColor) {
                    res.insert((r as i32, c as i32));
                }
            }
        }

        return res;
    }

    pub fn getLines(&self) -> Vec<Utils::pointSet> {
        let mut pp = Vec::<Utils::pointSet>::new();
        let mut temp = vec![Utils::pointSet::new(); 256];

        for r in 0..self.R {
            for c in 0..self.C {
                if (0 == self.board[r][c].hasLine()) {
                    continue;
                }
                temp[self.board[r][c].hasLine() as usize].insert((r as i32, c as i32));
            }
        }

        for x in temp {
            if (x.len() > 0) {
                pp.push(x.clone());
            }
        }

        return pp;
    }

    pub fn validateSinglePath(&self, p: Utils::point) -> bool {
        let line = self.getSingleLine(p);
        return self.validateSinglePathL(&line);
    }

    pub fn validateSinglePathL(&self, line: &Utils::pointSet) -> bool {
        let mut activeStarts = Utils::pointSet::new();
        let mut activeEnds = Utils::pointSet::new();

        let mut theStart = (-1, -1);
        let mut theEnd = (-1, -1);

        for i in line {
            // endpoints degree 1
            if let Some(pp) = self.getP(*i) {
                match pp {
                    EPuzzleEntity::Endpoint(ep) => {

                    },
                    _ => {}
                }
            }
        }


        return true;
    }

    // output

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