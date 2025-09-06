//! # Hi
//!

use fastnum::U512;

const BOARD_X: u8 = 17;
const BOARD_Y: u8 = 11;

#[derive(Clone, Copy)]
pub struct Letter {
    cells: U512,
    min_x: Option<u8>,
    min_y: Option<u8>,
    max_x: Option<u8>,
    max_y: Option<u8>,
}

impl Letter {
    fn new() -> Self {
        Letter {
            cells: U512::ZERO,
            min_x: None,
            min_y: None,
            max_x: None,
            max_y: None,
        }
    }

    fn calculate_bounds(&self) -> (u8, u8, u8, u8) {
        let min_x = self.min_x.unwrap_or(0);
        let min_y = self.min_y.unwrap_or(0);
        let max_x = self.max_x.unwrap_or(BOARD_X - 1);
        let max_y = self.max_y.unwrap_or(BOARD_Y - 1);
        (min_x, min_y, max_x, max_y)
    }

    fn calculate_bit_shift(x: u8, y: u8) -> u16 {
        (u16::from(x) * u16::from(BOARD_Y) + u16::from(y)) * 2
    }

    pub fn iter_state(&self) -> impl Iterator<Item = (u8, u8, CellState)> {
        (0..BOARD_X).flat_map(move |x| (0..BOARD_Y).map(move |y| (x, y, self.get(x, y))))
    }

    pub fn iter_bounded_state(&self) -> impl Iterator<Item = (u8, u8, CellState)> {
        let (min_x, min_y, max_x, max_y) = self.calculate_bounds();
        (min_x..=max_x).flat_map(move |x| (min_y..=max_y).map(move |y| (x, y, self.get(x, y))))
    }

    pub fn compress(&mut self) {
        let (min_x, min_y, max_x, max_y) = self.calculate_bounds();
        let mut new_letter = Letter::new();
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                new_letter.set(x - min_x, y - min_y, self.get(x, y));
            }
        }
        *self = new_letter;
    }

    pub fn get_compressed(&self) -> CompressedLetter {
        CompressedLetter(*self)
    }

    pub fn center(&mut self) {}

    pub fn set(&mut self, x: u8, y: u8, state: CellState) {
        // update mins/maxs
        self.min_x = Some(self.min_x.map_or(x, |min_x| min_x.min(x)));
        self.min_y = Some(self.min_y.map_or(y, |min_y| min_y.min(y)));
        self.max_x = Some(self.max_x.map_or(x, |max_x| max_x.max(x)));
        self.max_y = Some(self.max_y.map_or(y, |max_y| max_y.max(y)));

        let bit_index = Letter::calculate_bit_shift(x, y);
        self.cells = self.cells | (U512::from(state) << bit_index);
    }

    pub fn get(&self, x: u8, y: u8) -> CellState {
        let bit_index = Letter::calculate_bit_shift(x, y);
        let state = u8::try_from(self.cells << 510u16.saturating_sub(bit_index) >> 510).unwrap();
        CellState::from(state)
    }

    pub fn is_empty(&self) -> bool {
        self.cells == U512::ZERO
    }
}

impl std::fmt::Debug for Letter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (x, y, state) in self.iter_state() {
            write!(f, "{:?}", state)?;
            if y == BOARD_Y - 1 && x != BOARD_X - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct CompressedLetter(Letter);

impl std::fmt::Debug for CompressedLetter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut last_y = 0;
        for (_, y, state) in self.0.iter_bounded_state() {
            if y < last_y {
                writeln!(f)?;
            }
            write!(f, "{:?}", state)?;
            last_y = y;
        }
        Ok(())
    }
}

pub struct Drawing {}
pub enum CellState {
    Empty,
    Single,
    Double,
}

impl CellState {
    pub fn click(&mut self) {
        *self = match *self {
            CellState::Empty => CellState::Single,
            CellState::Single => CellState::Double,
            CellState::Double => CellState::Empty,
        };
    }
}

impl From<u8> for CellState {
    fn from(value: u8) -> Self {
        match value {
            0 => CellState::Empty,
            1 => CellState::Single,
            2 => CellState::Double,
            _ => panic!("Invalid cell state"),
        }
    }
}

impl From<CellState> for u8 {
    fn from(value: CellState) -> Self {
        match value {
            CellState::Empty => 0,
            CellState::Single => 1,
            CellState::Double => 2,
        }
    }
}

impl From<CellState> for U512 {
    fn from(value: CellState) -> Self {
        U512::from(u8::from(value))
    }
}

impl std::fmt::Debug for CellState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CellState::Empty => write!(f, "."),
            CellState::Single => write!(f, "o"),
            CellState::Double => write!(f, "#"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{CellState, Letter};

    #[test]
    fn test_compressed() {
        let mut letter = Letter::new();
        letter.set(0, 0, CellState::Single);
        assert_eq!(
            format!("{:?}", letter),
            "o..........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n..........."
        );
        let letter = letter.get_compressed();
        assert_eq!(format!("{:?}", letter), "o");
    }

    #[test]
    fn test_compression() {
        let mut letter = Letter::new();
        letter.set(1, 1, CellState::Single);
        assert_eq!(
            format!("{:?}", letter),
            "...........\n.o.........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n..........."
        );
        letter.set(3, 3, CellState::Single);
        assert_eq!(
            format!("{:?}", letter),
            "...........\n.o.........\n...........\n...o.......\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n...........\n..........."
        );
        letter.set(1, 3, CellState::Single);
        letter.set(3, 1, CellState::Single);
        letter.set(2, 2, CellState::Double);
        let letter = letter.get_compressed();
        assert_eq!(format!("{:?}", letter), "o.o\n.#.\no.o");
    }
}
