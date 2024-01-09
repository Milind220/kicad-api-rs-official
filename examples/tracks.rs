use kicad::KiCad;

fn main() {
    let kicad = KiCad::new().expect("KiCad not running");
    let board = kicad.get_open_board().expect("no board is open");
    let tracks = board.get_tracks().unwrap();

    println!("Deleting {} tracks", tracks.len());

    board.delete_tracks(&tracks).unwrap();
}