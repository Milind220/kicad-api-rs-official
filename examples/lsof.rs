use kicad::{DocumentType, KiCad, KiCadConnectionConfig};

fn main() {
    let k = KiCad::new(KiCadConnectionConfig::default()).expect("KiCad not running!");

    let docs_str = match k.get_open_documents(DocumentType::DOCTYPE_PCB) {
        Ok(docs) if docs.len() > 0 => docs
            .into_iter()
            .map(|doc| format!("{}", doc))
            .collect::<Vec<String>>()
            .join(", "),
        Ok(_) => String::from("none"),
        Err(e) => format!("error: {}", e),
    };

    println!("KiCad files open: {}", docs_str);
}
