use kicad::KiCad;

fn main() {
    let k = KiCad::new().expect("KiCad not running!");

    dbg!(k.get_tracks().unwrap());
}