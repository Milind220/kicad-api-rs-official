use kicad::KiCad;

fn main() {
    let kicad = KiCad::new().expect("KiCad not running");
    let board = kicad.get_open_board().expect("no board is open");
    let mut tracks = board.get_tracks().unwrap();

    for track in &mut tracks {
        track.set_start((0, 0));
    }

    board.update_tracks(&tracks).unwrap();
}