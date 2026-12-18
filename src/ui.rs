use crate::data::*;

pub fn afficher_plateau(grille: &Vec<Vec<Cell>>) {
    // Première ligne : numéros de colonnes
    print!("   |");
    for x in 0..GRID_WIDTH {
        print!("{:2} |", x);
    }

    println!();

    // Corps du plateau : chaque ligne avec numéro de ligne et symbole
    for y in 0..GRID_HEIGHT {
        print!("{:2} |", y);
        for x in 0..GRID_WIDTH {
            let cell = grille[y][x];
            let symbole = symbole_cellule(cell);
            print!(" {}  ", symbole);
        }
        println!();
    }
}

// Symbole à afficher pour une cellule donnée
fn symbole_cellule(cell: Cell) -> char {
    if cell.is_revealed {
        if cell.is_mine {
            SYMBOL_MINE
        } else if cell.adjacent_mines > 0 {
            cell.adjacent_mines.to_string().chars().next().unwrap()
        } else {
            SYMBOL_EMPTY
        }
    } else if cell.is_flagged {
        SYMBOL_FLAG
    } else {
        SYMBOL_HIDDEN
    }
}