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
    grid.set(0, 2, &pd);

    grid.defaultDiagonal();

    let path = vec![(0, 0), (0, 2), (2, 2)];
    grid.drawPath(path, 1);

    println!("grid: \n{:?}", grid);
    println!("grid.disp(): \n{}", grid.disp());

    println!("(0, 0): {:?}", grid.board[0][0]);
    println!("get(0, 0) = {:?}", grid.get(0, 0));
    println!("get(0, -1) = {:?}", grid.get(0, -1));

    println!("{:?}", GridUtils::getViolationsNoRecursion(&mut grid));

    println!("LINES {:?}", grid.getLines());

    let aabb = ((8, 0), (2, 6));
    let ccdd = Utils::resetBB(aabb);
    println!("{:?} {:?} {:?}", aabb, ccdd, Utils::dims(ccdd));
}
