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

    fn max_x(&self) -> usize {
        self.red_tiles.iter().map(|t| t.x).max().unwrap_or(0)
    }

    fn max_y(&self) -> usize {
        self.red_tiles.iter().map(|t| t.y).max().unwrap_or(0)
    }
}

use std::fmt;

impl fmt::Display for TileFloor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        let mut s: Vec<Vec<&'static str>> = (0..self.max_y() + 2)
            .map(|_| (0..self.max_x() + 3).map(|_| "◻️").collect())
            .collect();

        for tile in &self.red_tiles {
            s[tile.y][tile.x] = "🟥";
        }

        for line in s {
            writeln!(f, "{}", line.join(""))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_input() {
        let input = std::fs::read_to_string("input.txt").unwrap();

        let input_case = TileFloor::new(input);
        println!("{}", input_case);

        let expected_output = "\
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️🟥◻️◻️◻️🟥◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️🟥◻️◻️◻️◻️🟥◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️🟥◻️◻️◻️◻️◻️◻️🟥◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️🟥◻️🟥◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️";
        println!("{}", expected_output);

        assert_eq!(
            input_case.to_string(),
            "\
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️🟥◻️◻️◻️🟥◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️🟥◻️◻️◻️◻️🟥◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️🟥◻️◻️◻️◻️◻️◻️🟥◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️🟥◻️🟥◻️◻️
◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️◻️
"
        );
    }
}
