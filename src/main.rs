mod data;
mod cell;
mod ui;

use data::*;
use ui::afficher_plateau;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};

use std::io::{stdout, Write};

use crate::data::GameState::InProgress;

fn main() -> std::io::Result<()> {
    let grille = vec![vec![Cell::new(); GRID_WIDTH]; GRID_HEIGHT];

    let plateau = Board {
        width: GRID_WIDTH,
        height: GRID_HEIGHT,
        cells: grille,
    };  

    let mut jeu = Game {
        board: plateau,
        state: GameState::NotStarted,
    };

    let mut cursor_x = 0;
    let mut cursor_y = 0;

    enable_raw_mode()?;

    jeu.state = GameState::InProgress;

    loop {
        execute!(std::io::stdout(), Clear(ClearType::All), cursor::MoveTo(0, 1))?;
        
        afficher_plateau(&jeu.board, cursor_x, cursor_y);
        println!("Flèches pour bouger, 'q' pour quitter, SPACE pour découvrir une case, 'f' pour poser un drapeau\r\n");

        stdout().flush()?;

        if let Event::Key(key_event) = event::read()? {
            match key_event.code {
                KeyCode::Up => {
                    // Évite de descendre sous 0
                    if cursor_y > 0 {
                        cursor_y -= 1;
                    }
                }
                KeyCode::Down => {
                    // Évite de dépasser la hauteur de la grille
                    if cursor_y + 1 < jeu.board.height {
                        cursor_y += 1;
                    }
                }
                KeyCode::Left => {
                    if cursor_x > 0 {
                        cursor_x -= 1;
                    }
                }
                KeyCode::Right => {
                    if cursor_x + 1 < jeu.board.width {
                        cursor_x += 1;
                    }
                }
                KeyCode::Char('f') => {
                    jeu.board.cells[cursor_y][cursor_x].flag();
                }
                KeyCode::Char(' ') => {
                    jeu.board.cells[cursor_y][cursor_x].reveal();
                }
                KeyCode::Char('q') => {
                    break;
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    Ok(())
}
