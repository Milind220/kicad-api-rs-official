//! # KiCad IPC API Bindings
//!
//! `kicad-api-rs` is a library providing bindings to the KiCad IPC API, which allows external
//! applications to communicate with a running instance of KiCad.  This can be used to build
//! plugins that are launched by KiCad, but also to enable standalone applications to interface
//! with KiCad.

use nng::{Protocol, Socket};
use num_traits::{FromPrimitive, Num, ToPrimitive};
use protobuf::well_known_types::any::Any;
use protobuf::{EnumOrUnknown, Message, MessageFull};
use std::fmt::Display;

#[macro_use]
extern crate quick_error;

pub mod board;
mod protos;

use crate::board::Board;
use crate::protos::base_commands::*;
use crate::protos::base_types::DocumentSpecifier;
use crate::protos::editor_commands::*;
use crate::protos::envelope::*;

pub use crate::protos::base_types::DocumentType;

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
    socket: Box<Socket>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct KiCadVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub full: String,
}

impl KiCadVersion {
    pub fn new(major: u32, minor: u32, patch: u32, full: String) -> KiCadVersion {
        KiCadVersion {
            major,
            minor,
            patch,
            full,
        }
    }
}

impl Display for KiCadVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.full)
    }
}

// KiCad uses 64-bit nanometers for all measurements in the API
type Coord = i64;

pub fn to_mm(iu: Coord) -> f64 {
    iu as f64 / 1_000_000f64
}

pub fn from_mm<F: Num + ToPrimitive + FromPrimitive>(x: F) -> Coord {
    (x * F::from_f64(1_000_000f64).unwrap()).to_i64().unwrap()
}

impl KiCad {
    pub fn new() -> KiCadResult<KiCad> {
        let socket = Socket::new(Protocol::Req0)?;
        socket.dial("ipc:///tmp/kicad.sock")?;

        Ok(KiCad {
            socket: Box::new(socket),
        })
    }

    fn send_envelope(&self, req: ApiRequest) -> KiCadResult<ApiResponse> {
        self.socket.send(req.write_to_bytes()?.as_slice())?;
        let response = ApiResponse::parse_from_bytes(self.socket.recv()?.as_slice())?;

        match response.status.status.enum_value_or_default() {
            ApiStatusCode::AS_OK => Ok(response),
            _ => Err(KiCadError::ApiError(format!(
                "KiCad API returned error: {}",
                response.status.error_message
            ))),
        }
    }

    fn send_request<T: MessageFull, U: MessageFull>(&self, message: T) -> KiCadResult<U> {
        let mut req = ApiRequest::new();
        req.message = Some(Any::pack(&message)?).into();
        let rep = self.send_envelope(req)?;
        let message = Any::unpack::<U>(rep.message.get_or_default())?;
        match message {
            Some(message) => Ok(message),
            None => Err(KiCadError::ApiError(format!(
                "could not unpack {} from API response",
                U::descriptor().name()
            ))),
        }
    }

    pub fn get_version(&self) -> KiCadResult<String> {
        let reply: GetVersionResponse = self.send_request(GetVersion::new())?;
        Ok(reply.version.full_version.clone())
    }

    pub fn get_open_documents(
        &self,
        doc_type: DocumentType,
    ) -> KiCadResult<Vec<DocumentSpecifier>> {
        let mut message = GetOpenDocuments::new();
        message.type_ = EnumOrUnknown::from(doc_type);
        Ok(self
            .send_request::<_, GetOpenDocumentsResponse>(message)?
            .documents)
    }

    pub fn get_board(&self, doc: &DocumentSpecifier) -> KiCadResult<Board> {
        Ok(Board {
            kicad: self,
            doc: doc.clone(),
        })
    }

    pub fn get_open_board(&self) -> KiCadResult<Board> {
        let docs = self
            .get_open_documents(DocumentType::DOCTYPE_PCB)
            .unwrap_or_default();

        match docs.first() {
            Some(doc) => self.get_board(doc),
            _ => Err(KiCadError::ApiError(String::from("no boards are open"))),
        }
    }
}
