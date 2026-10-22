//! //Punto de entrada: arma `Game`, corre el loop y restaura el terminal al salir.
//! //Solo cablea módulos; las reglas del juego viven en `game`.
use tetris::board::{BOARD_H, BOARD_W, Board, Cell};

pub fn main() {
    let mut board = Board::new();
    board.set(3, 7, Cell::Filled);

    for y in 0..BOARD_H {
        for x in 0..BOARD_W {
            let c = match board.get(x, y) {
                Cell::Empty => '.',
                Cell::Filled => '#',
            };
            print!("{c}");
        }
        println!();
    }
}
