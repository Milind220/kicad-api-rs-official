use std::fmt::Display;
use nng::{Protocol, Socket};

use protobuf::{Message, MessageField, EnumOrUnknown};
use protobuf::well_known_types::any::Any;

#[macro_use] extern crate quick_error;

use protos::envelope::*;
use protos::base_commands::*;
use protos::base_types::*;
use protos::editor_commands::*;

mod protos;

quick_error! {
    #[derive(Debug)]
    pub enum KiCadError {
        ConnectionFailed(err: nng::Error) {
            display("could not connect to KiCad: {}", err)
            from()
            from(e: (nng::Message, nng::Error)) -> (e.1)
        }
        ProtocolError(err: protobuf::Error) {
            display("could not decode message: {}", err)
            from()
        }
        ApiError(msg: String) {
            from()
        }
    }
}

type KiCadResult<T> = Result<T, KiCadError>;

/// Represents a connection to KiCad and its top-level API calls.
#[derive(Debug)]
pub struct KiCad {
    socket: Box<Socket>
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct KiCadVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub full: String
}

impl KiCadVersion {
    pub fn new(major: u32,
               minor: u32,
               patch: u32,
               full: String) -> KiCadVersion {
        KiCadVersion { major, minor, patch, full }
    }
}

impl Display for KiCadVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.full)
    }
}

impl KiCad {
    pub fn new() -> KiCadResult<KiCad> {
        let socket = Socket::new(Protocol::Req0)?;
        socket.dial("ipc:///tmp/kicad.sock")?;

        Ok(KiCad { socket: Box::new(socket) })
    }

    pub fn get_version(&self) -> KiCadResult<String> {
        let mut req = ApiRequest::new();

        req.message = MessageField::some(Any::pack(&GetVersion::new()).unwrap());

        self.socket.send(req.write_to_bytes()?.as_slice())?;

        let rep = ApiResponse::parse_from_bytes(self.socket.recv()?.as_slice())?;

        match rep.error.status.enum_value_or_default() {
            ApiStatus::AS_OK => (),
            _ => return Err(
                KiCadError::ApiError(format!("KiCad API returned error: {}",
                                             rep.error.error_message)))
        }

        let message = Any::unpack::<GetVersionResponse>(rep.message.get_or_default())?;

        match message {
            Some(r) => Ok(r.version.full_version.clone()),
            None => Err(KiCadError::ApiError(String::from("KiCad API returned an empty reply")))
        }
    }

    pub fn get_open_documents(&self) -> KiCadResult<Vec<DocumentSpecifier>> {
        let mut req = ApiRequest::new();

        let mut message = GetOpenDocuments::new();
        message.type_ = EnumOrUnknown::from(DocumentType::DOCTYPE_PCB);
        req.message = MessageField::some(Any::pack(&message).unwrap());

        self.socket.send(req.write_to_bytes()?.as_slice())?;

        let rep = ApiResponse::parse_from_bytes(self.socket.recv()?.as_slice())?;

        match rep.error.status.enum_value_or_default() {
            ApiStatus::AS_OK => (),
            _ => return Err(
                KiCadError::ApiError(format!("KiCad API returned error: {}",
                                             rep.error.error_message)))
        }

        let message = Any::unpack::<GetOpenDocumentsResponse>(rep.message.get_or_default())?;

        match message {
            Some(r) => {
                Ok(r.documents)
            },
            None => Err(KiCadError::ApiError(String::from("KiCad API returned an empty reply")))
        }
    }
}
