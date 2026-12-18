// src/data/mod.rs
pub mod game_state;
pub mod structures;
pub mod constant;

// Ré-exporte tout à la racine de "data"
pub use game_state::*;
pub use structures::*;
pub use constant::*;
