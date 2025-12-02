fn main() {
    let mut dial = Dial::default();

    let input = std::fs::read_to_string("input.txt").unwrap();
    for line in input.lines() {
        let dir = if &line[0..1] == "L" { Dir::L } else { Dir::R };

        let amt: i32 = line[1..].parse().unwrap();
        dial.spin(dir, amt);
    }

    println!("{}", dial.zero_times);
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Dir {
    L,
    R,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Dial {
    position: i32,
    zero_times: usize,
}

impl Default for Dial {
    fn default() -> Self {
        Self {
            position: 50,
            zero_times: 0,
        }
    }
}

impl Dial {
    fn spin(&mut self, dir: Dir, amt: i32) {
        for _ in 0..amt {
            match dir {
                Dir::L => self.position -= 1,
                Dir::R => self.position += 1,
            }

            if self.position == 100 {
                self.position = 0;
            }

            if self.position == -1 {
                self.position = 99;
            }

            if self.position == 0 {
                self.zero_times += 1;
            }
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
        assert_eq!(dial.zero_times, 1);

        dial.spin(Dir::L, 2);
        assert_eq!(dial.position, 99);
        assert_eq!(dial.zero_times, 2);
    }

    #[test]
    fn small_input() {
        let mut dial = Dial::default();

        dial.spin(Dir::L, 68);
        assert_eq!(dial.position, 82);
        assert_eq!(dial.zero_times, 1);

        dial.spin(Dir::L, 30);
        assert_eq!(dial.position, 52);
        assert_eq!(dial.zero_times, 1);

        dial.spin(Dir::R, 48);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.zero_times, 2);

        dial.spin(Dir::L, 5);
        assert_eq!(dial.position, 95);
        assert_eq!(dial.zero_times, 2);

        dial.spin(Dir::R, 60);
        assert_eq!(dial.position, 55);
        assert_eq!(dial.zero_times, 3);

        dial.spin(Dir::L, 55);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.zero_times, 4);

        dial.spin(Dir::L, 1);
        assert_eq!(dial.position, 99);
        assert_eq!(dial.zero_times, 4);

        dial.spin(Dir::L, 99);
        assert_eq!(dial.position, 0);
        assert_eq!(dial.zero_times, 5);

        dial.spin(Dir::R, 14);
        assert_eq!(dial.position, 14);
        assert_eq!(dial.zero_times, 5);

        dial.spin(Dir::L, 82);
        assert_eq!(dial.position, 32);
        assert_eq!(dial.zero_times, 6);
    }

    #[test]
    fn roundy_round() {
        let mut dial = Dial::default();

        dial.spin(Dir::R, 1000);
        assert_eq!(dial.position, 50);
        assert_eq!(dial.zero_times, 10);
    }
}
