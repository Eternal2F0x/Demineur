use crate::data::*;

pub fn afficher_plateau(board: &Board, user_x: usize, user_y: usize) {

    // Première ligne : numéros de colonnes
    print!("   |");
    for x in 0..board.width {
        print!("{:2} |", x);
    }

    print!("\r\n");

    // Corps du plateau : chaque ligne avec numéro de ligne et symbole
    for y in 0..board.height {
        print!("{:2} |", y);
        for x in 0..board.width {
            let cell = &board.cells[y][x];
            let symbole = symbole_cellule(cell);
            if user_x == x && user_y == y {
                print!("[{}] ", symbole);
            } else {
                print!(" {}  ", symbole);
            }
        }
        print!("\r\n");
    }
}

// Symbole à afficher pour une cellule donnée
fn symbole_cellule(cell: &Cell) -> char {
    if cell.is_revealed()    {
        if cell.is_bombed() {
            SYMBOL_MINE
        } else if cell.adjacent_mines > 0 {
            cell.adjacent_mines.to_string().chars().next().unwrap()
        } else {
            SYMBOL_EMPTY
        }
    } else if cell.is_flagged() {
        SYMBOL_FLAG
    } else {
        SYMBOL_HIDDEN
    }
}