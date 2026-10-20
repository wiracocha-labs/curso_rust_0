//corazon de todo el archivo

fn five() -> i32 {
    5
}

fn texto() -> String {
    "cinco".to_string()
}

fn main() {
    println!("tengo {} años, {}", texto(), five())
}
