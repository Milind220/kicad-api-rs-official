use protobuf::MessageField;
use protobuf::well_known_types::any::Any;

use protos::envelope::*;
use protos::base_commands::*;

mod protos;

fn get_version() -> Result<String, protobuf::Error> {
    let mut a = ApiRequest::new();
    let r = GetVersion::new();

    a.message = MessageField::some(Any::pack(&r)?);
    
    Ok("".to_string())
}

#[test]
fn test_get_version() {
    let version = get_version().unwrap();
    println!("Version: {}", version);
    assert!(version.len() > 0);
}