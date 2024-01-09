use kicad::KiCad;

fn main() {
    let k = KiCad::new().expect("KiCad not running!");

    let tracks = k.get_tracks().unwrap();

    println!("Deleting {} tracks", tracks.len());

    k.delete_tracks(&tracks).unwrap();
}