use crate::data::Cell;

impl Cell {
    pub fn new () -> Self {
        Cell {
            is_mine: false,
            is_revealed: false,
            is_flagged: false,
            adjacent_mines: 0,
        }
    }

    pub fn reveal(&mut self) {
        self.is_revealed = true;
    }

    pub fn flag(&mut self) {
        self.is_flagged = true;
    }

    pub fn mine(&mut self) {
        self.is_mine = true;
    }

    pub fn set_adjacent_mines(&mut self, count: u8) {
        self.adjacent_mines = count;
    }

    pub fn is_flagged(&self) -> bool {
        return self.is_flagged
    }

    pub fn is_revealed(&self) -> bool {
        return self.is_revealed
    }

    pub fn is_bombed(&self) -> bool {
        return self.is_mine
    }

}