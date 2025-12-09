fn main() {}

struct TileFloor {
    red_tiles: Vec<Tile>,
}

struct Tile {
    x: usize,
    y: usize,
}

impl TileFloor {
    fn new(input: String) -> Self {
        let mut red_tiles = vec![];

        for line in input.lines() {
            let coords: Vec<_> = line.split(',').collect();
            red_tiles.push(Tile {
                x: coords[0].parse().unwrap(),
                y: coords[1].parse().unwrap(),
            });
        }

        Self { red_tiles }
    }
}

use std::fmt;

impl fmt::Display for TileFloor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_input() {
        let input = std::fs::read_to_string("input.txt").unwrap();
        let input_case = TileFloor::new(input);
        assert_eq!(
            input_case.to_string(),
            "\
..............
.......#...#..
..............
..#....#......
..............
..#......#....
..............
.........#.#..
.............."
        );
    }
}
