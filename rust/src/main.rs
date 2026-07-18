pub mod PuzzleEntity;
pub mod EPuzzleEntity;
pub mod EntityColor;
pub mod Grid;

use PuzzleEntity::IPuzzleEntity;

fn main() {
    println!("{}", EntityColor::Color::RGB_RED as u32);
    println!("{}", EntityColor::COLORS.len());

    let thing = PuzzleEntity::PuzzleEntity::default();
    println!("{:?}", thing);
    println!("{:?}", thing.getregs());

    let mut thing2 = PuzzleEntity::Endpoint{ isStart: false, ..PuzzleEntity::Endpoint::default() };
    thing2.init();
    println!("{:?}", thing2);


    let mut grid = Grid::Grid::new(3, 3);

    let ep = EPuzzleEntity::EPuzzleEntity::Endpoint(thing2);

    println!(">>> {:?}\n", ep);

    grid.set(0, 0, &ep);

    println!("{:?}", grid);
    println!("{}", grid.disp());
}
