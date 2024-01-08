use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use prettyplease;
use quote::{format_ident, quote};
use syn;
use walkdir::{DirEntry, WalkDir};

#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
enum EnumMapValue {
    Key(String),
    Value(isize)
}

#[derive(Serialize, Deserialize, Debug)]
struct EnumDefinition {
    #[serde(rename = "type")]
    typename: String,
    values: Vec<HashMap<String, EnumMapValue>>
}

fn main() {
    assert!(Path::new("kicad/api/proto").try_exists().unwrap_or(false),
            "KiCad API protobuf definitions not found. Make sure the submodule is initialized!");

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

    protobuf_codegen::Codegen::new()
        .protoc()
        .include(Path::new("kicad/api/proto"))
        .inputs(&protos)
        .cargo_out_dir("proto")
        .run_from_script();

    println!("cargo:rerun-if-changed=build_input/enums.json");
    let json_path = Path::new("build_input/enums.json");
    let json_file = fs::File::open(json_path).unwrap();
    let reader = BufReader::new(json_file);
    let enums: Vec<EnumDefinition> = serde_json::from_reader(reader).unwrap();

    let mut tokens: Vec<proc_macro2::TokenStream> = vec![];

    for definition in enums {

        let mut keys: Vec<proc_macro2::Ident> = vec![];
        let mut values: Vec<isize> = vec![];

        for kv_map in definition.values {
            let key = match kv_map.get("key").unwrap() {
                EnumMapValue::Key(s) => Some(s),
                _ => None
            };
            let key = key.expect("invalid enum key definition");
            keys.push(format_ident!("{}", key));

            let value = match kv_map.get("value").unwrap() {
                EnumMapValue::Value(s) => Some(s),
                _ => None
            };
            let value = value.expect("invalid enum key definition");
            values.push(*value);
        }
           
        let name = format_ident!("{}", definition.typename);

        tokens.push(quote! {
            #[allow(non_camel_case_types, dead_code)]
            pub enum #name {
                #( #keys = #values ),
                *
            }
        });
    }

    let tokens = quote! {
        #( #tokens )*
    };

    println!("{}", tokens.to_string());

    let generated = syn::parse2(tokens).unwrap();
    let formatted = prettyplease::unparse(&generated);

    let out_dir = env::var_os("OUT_DIR").unwrap();
    let enum_file = Path::new(&out_dir).join("proto/enums.rs");

    fs::write(&enum_file, formatted).unwrap();
}