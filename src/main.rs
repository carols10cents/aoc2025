fn main() {
    let mut dial = Dial::default();

    let input = std::fs::read_to_string("input.txt").unwrap();
    for line in input.lines() {
        let dir = if &line[0..1] == "L" { Dir::L } else { Dir::R };

        let amt: i32 = line[1..].parse().unwrap();
        dial.spin(dir, amt);
    }

    println!("{}", dial.num_times_at_zero);
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Dir {
    L,
    R,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Dial {
    position: i32,
    num_times_at_zero: usize,
}

impl Default for Dial {
    fn default() -> Self {
        Self {
            position: 50,
            num_times_at_zero: 0,
        }
    }
}

impl Dial {
    fn spin(&mut self, dir: Dir, amt: i32) {
        match dir {
            Dir::L => {
                let new_pos = (self.position - amt) % 100;

                if new_pos < 0 {
                    self.position = 100 + new_pos;
                } else {
                    self.position = new_pos;
                }
            }
            Dir::R => {
                let new_pos = (self.position + amt) % 100;
                self.position = new_pos;
            }
        }

        if self.position == 0 {
            self.num_times_at_zero += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraparound() {
        let mut dial = Dial::default();
        dial.spin(Dir::R, 51);
        assert_eq!(dial.position, 1);

        dial.spin(Dir::L, 2);
        assert_eq!(dial.position, 99);
    }

    #[test]
    fn small_input() {
        let mut dial = Dial::default();

        dial.spin(Dir::L, 68);
        assert_eq!(dial.position, 82);

        dial.spin(Dir::L, 30);
        assert_eq!(dial.position, 52);

        dial.spin(Dir::R, 48);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.num_times_at_zero, 1);

        dial.spin(Dir::L, 5);
        assert_eq!(dial.position, 95);

        dial.spin(Dir::R, 60);
        assert_eq!(dial.position, 55);

        dial.spin(Dir::L, 55);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.num_times_at_zero, 2);

        dial.spin(Dir::L, 1);
        assert_eq!(dial.position, 99);

        dial.spin(Dir::L, 99);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.num_times_at_zero, 3);

        dial.spin(Dir::R, 14);
        assert_eq!(dial.position, 14);

        dial.spin(Dir::L, 82);
        assert_eq!(dial.position, 32);

        assert_eq!(dial.num_times_at_zero, 3);
    }
}
