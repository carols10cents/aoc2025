fn main() {
    println!("Hello, world!");
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Dir {
    L,
    R,
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Dial {
    position: i32,
}

impl Default for Dial {
    fn default() -> Self {
        Self { position: 50 }
    }
}

impl Dial {
    fn spin(&mut self, dir: Dir, amt: i32) {
        match dir {
            Dir::L => {
                let new_pos = (self.position - amt).abs() % 100;
                self.position = 100 - new_pos;
            }
            Dir::R => {
                let new_pos = (self.position + amt) % 100;
                self.position = new_pos;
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

        dial.spin(Dir::L, 2);
        assert_eq!(dial.position, 99);
    }
}