struct Game {
    board: Board,
    state: GameState
}

struct Board {
    width: usize,
    height: usize
}

struct Cell {
    is_mine: bool,
    is_revealed: bool,
    is_flagged: bool,
    adjacent_mines: u8
}