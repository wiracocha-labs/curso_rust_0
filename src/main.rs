//! //Punto de entrada: arma `Game`, corre el loop y restaura el terminal al salir.
//! //Solo cablea módulos; las reglas del juego viven en `game`.

pub fn five() -> i32 {
    5
}

pub fn texto() -> String {
    "cinco".to_string()
}

pub fn main() {
    println!("tengo {} años, {}", texto(), five())
}
