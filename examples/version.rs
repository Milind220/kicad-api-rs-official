use kicad::{KiCad, KiCadConnectionConfig};

fn main() {
    let k = KiCad::new(KiCadConnectionConfig::default()).expect("KiCad not running!");
    println!("Connected to KiCad {}", k.get_version().unwrap());
}
