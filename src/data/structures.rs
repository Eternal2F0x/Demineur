use self::game_state::*;
use self::constant::*;
pub struct Game {
    board: Board,
    state: GameState,
}

pub struct Board {
    width: constant::GRID_WIDTH,
    height: constant::GRID_HEIGHT,
    cells: Vec<Vec<Cell>>,
}

pub struct Cell {
    is_mine: bool,
    is_revealed: bool,
    is_flagged: bool,
    adjacent_mines: u8,
}
