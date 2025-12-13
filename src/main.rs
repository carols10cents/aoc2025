fn main() {}

#[derive(Debug, Clone)]
struct TileFloor {
    red_tiles: Vec<Tile>,
}

#[derive(Debug, Copy, Clone)]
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

    fn max_rectangle_area(&self) -> usize {
        let mut max = 0;
        for tile in &self.red_tiles {
            for other_tile in &self.red_tiles {
                display_filled_area(self.to_grid, tile, other_tile);
                let area = (other_tile.x as i32 - tile.x as i32 + 1).abs()
                    * (other_tile.y as i32 - tile.y as i32 + 1).abs();
                if area > max {
                    max = area;
                }
            }
        }

        max as usize
    }

    fn to_grid(&self) -> Vec<Vec<&'static str>> {
        let mut s: Vec<Vec<&'static str>> = (0..self.max_y() + 2)
            .map(|_| (0..self.max_x() + 3).map(|_| "◻️").collect())
            .collect();

        for tile in &self.red_tiles {
            s[tile.y][tile.x] = "🟥";
        }

        s
    }
}

fn display_filled_area(mut grid: Vec<Vec<&'static str>>, tile: )

use std::fmt;

impl fmt::Display for TileFloor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        let s = self.to_grid();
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

        assert_eq!(input_case.max_rectangle_area(), 50);
    }
}
