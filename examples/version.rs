use kicad::KiCad;

fn main() {
    let k = KiCad::new().expect("KiCad not running!");
    println!("Connected to KiCad {}", k.get_version().unwrap());
}
