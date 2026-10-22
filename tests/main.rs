use tetris::prueba::{five, texto};

#[test]
fn five_devuelve_cinco() {
    assert_eq!(five(), 5)
}

#[test]
fn texto_devuelve_cinco() {
    assert_eq!(texto(), "cinco")
}
