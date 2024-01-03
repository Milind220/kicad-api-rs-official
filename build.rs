use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

fn main() {
    assert!(Path::new("kicad/api/proto").try_exists().unwrap_or(false),
            "KiCad API protobuf definitions not found. \
 Make sure the kicad submodule is initialized!");

    println!("cargo:rerun-if-changed=kicad/api/proto");

    let mut protos: Vec<PathBuf> = vec![];
    let walker = WalkDir::new("kicad/api/proto").into_iter();

    fn is_proto(e: &DirEntry) -> bool {
        e.file_name()
         .to_str()
         .map(|s| s.ends_with(".proto"))
         .unwrap_or(false)
    }

    for entry in walker.filter_entry(|e| is_proto(e) || e.file_type().is_dir())
    {
        if !entry.as_ref().unwrap().file_type().is_dir() {
            protos.push(entry.unwrap().into_path());
        }
    }

    dbg!(&protos);

    protobuf_codegen::Codegen::new()
        .protoc()
        .includes(&["kicad/api/proto"])
        .inputs(&protos)
        .cargo_out_dir("proto")
        .run_from_script();
}