use super::game_state::*;
use super::constant::*;
pub struct Game {
    pub board: Board,
    pub state: GameState,
}

pub struct Board {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<Cell>>,
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub is_mine: bool,
    pub is_revealed: bool,
    pub is_flagged: bool,
    pub adjacent_mines: u8,
}
