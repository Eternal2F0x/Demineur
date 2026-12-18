impl Cell {
    fn new () -> Self {
        Cell {
            is_mine: false,
            is_revealed: false,
            is_flagged: false,
            adjacent_mines: 0,
        }
    }

    fn reveal() {
        is_revealed = true;
    }

    fn flag() {
        is_flagged = true;
    }

    fn mine() {
        is_mine = true;
    }

    fn set_adjacent_mines(count: u8) {
        adjacent_mines = count;
    }
}