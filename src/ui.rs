use crate::data::*;

pub fn afficher_plateau(grille: &Vec<Vec<Cell>>) {
    // Première ligne : numéros de colonnes
    print!("   ");
    for x in 0..GRID_WIDTH {
        print!("{:2} ", x);
    }

    println!();

    // Corps du plateau : chaque ligne avec numéro de ligne et symbole
    for y in 0..GRID_HEIGHT {
        print!("{:2} | ", y);
        for x in 0..GRID_WIDTH {
            let cell = grille[x][y];
            let symbole = symbole_cellule(cell);
            print!("{} ", symbole);
        }
        println!();
    }
}

// Symbole à afficher pour une cellule donnée
fn symbole_cellule(cell: Cell) -> char {
    let symbole;
    if (cell.is_revealed) {
        if (cell.is_mine) {
            symbole = SYMBOL_MINE;
        } else {
            symbole = SYMBOL_EMPTY;
        }
    } else if (cell.is_flagged) {
        symbole = SYMBOL_FLAG;
    } else {
        symbole = SYMBOL_HIDDEN;
    }
    return symbole;
}