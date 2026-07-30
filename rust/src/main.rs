pub mod PuzzleEntity;
pub mod EPuzzleEntity;
pub mod EntityColor;
pub mod Grid;
pub mod GridUtils;
pub mod Utils;

use PuzzleEntity::IPuzzleEntity;

fn main() {
    println!("{}", EntityColor::Color::RGB_RED as u32);
    println!("{}", EntityColor::COLORS.len());

    let thing = PuzzleEntity::PuzzleEntity::default();
    println!("{:?}", thing);
    println!("{:?}", thing.getregs());

    let mut thing2 = PuzzleEntity::Endpoint{ isStart: true, ..PuzzleEntity::Endpoint::default() };
    thing2.init();
    println!("{:?}", thing2);


    let mut grid = Grid::Grid::new(3, 3);

    let ep = EPuzzleEntity::EPuzzleEntity::Endpoint(thing2);

    let mut thing3 = PuzzleEntity::Endpoint{ isStart: false, ..PuzzleEntity::Endpoint::default() };
    thing3.init();
    let ep2 = EPuzzleEntity::EPuzzleEntity::Endpoint(thing3);

    let mut dot = PuzzleEntity::PathDot{ restriction: 0, ..PuzzleEntity::PathDot::default() };
    let pd = EPuzzleEntity::EPuzzleEntity::PathDot(dot);

    println!(">>> {:?}\n", ep);

    grid.set(0, 0, &ep);
    grid.set(0, 2, &pd);
    grid.set(2, 2, &ep2);

    grid.board[0][0].setPath(true);
    grid.board[0][1].setPath(true);
    grid.board[2][1].setPath(true);
    grid.board[1][0].setPath(true);
    grid.board[1][2].setPath(true);
    grid.board[2][0].setPath(true);

    println!("grid: \n{:?}", grid);
    println!("grid.disp(): \n{}", grid.disp());

    println!("(0, 0): {:?}", grid.board[0][0]);

    println!("{:?}", GridUtils::getViolationsNoRecursion(&mut grid));
}
