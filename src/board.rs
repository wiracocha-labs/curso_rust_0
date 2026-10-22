pub const BOARD_W: usize = 10;
pub const BOARD_H: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Filled,
}

pub struct Board {
    cells: [[Cell; BOARD_W]; BOARD_H],
}

impl Board {
    pub fn new() -> Self {
        Board {
            cells: [[Cell::Empty; BOARD_W]; BOARD_H],
        }
    }
    pub fn get(&self, x: usize, y: usize) -> Cell {
        self.cells[y][x]
    }
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        self.cells[y][x] = cell;
    }
    pub fn in_bounds(x: i32, y: i32) -> bool {
        x >= 0 && x < BOARD_W as i32 && y >= 0 && y < BOARD_H as i32
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}
