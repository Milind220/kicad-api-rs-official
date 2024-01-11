use kicad::{KiCad, from_mm};
use kicad::board::ArcTrack;

fn main() {
    let kicad = KiCad::new().expect("KiCad not running");
    let board = kicad.get_open_board().expect("no board is open");
    let mut tracks = board.get_tracks().unwrap();

    for track in &mut tracks {
        track.set_start((from_mm(10), from_mm(20.5)));
    }

    board.update_tracks(&tracks).unwrap();

    let mut arcs = vec![ArcTrack::new(); 10];

    for arc in &mut arcs {
        arc.set_start((from_mm(20), from_mm(20.5)));
        arc.set_end((from_mm(25), from_mm(22.5)));
    }

    //board.add_items(arcs);
}