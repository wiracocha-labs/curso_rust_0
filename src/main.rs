//! //Punto de entrada: arma `Game`, corre el loop y restaura el terminal al salir.
//! //Solo cablea módulos; las reglas del juego viven en `game`.

fn five() -> i32 {
    5
}

fn texto() -> String {
    "cinco".to_string()
}

fn main() {
    println!("tengo {} años, {}", texto(), five())
}
