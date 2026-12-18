mod data;
mod cell;
mod ui;

use data::*;
use ui::afficher_plateau;

fn main() {
    println!("Bienvenue dans le Demineur !");

    let grille = vec![vec![Cell::new(); GRID_WIDTH]; GRID_HEIGHT];

    let plateau = Board {
        width: GRID_WIDTH,
        height: GRID_HEIGHT,
        cells: grille,
    };

    let jeu = Game {
        board: plateau,
        state: GameState::NotStarted,
    };
    afficher_plateau(&jeu.board.cells);
}
