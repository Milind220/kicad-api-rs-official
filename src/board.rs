use protobuf::well_known_types::any::Any;

use crate::{Coord, KiCad, KiCadError, KiCadResult};
use crate::protos;
use crate::protos::base_types::*;
use crate::protos::editor_commands::*;
use crate::enums::KICAD_T;

#[derive(Debug)]
pub struct Board<'a> {
    pub(crate) kicad: &'a KiCad,
    pub(crate) doc: DocumentSpecifier
}

impl Board<'_> {
    fn create_item_header(&self) -> ItemHeader {
        let mut header = ItemHeader::new();
        header.document = Some(self.doc.clone()).into();
        header
    }

    pub fn name(&self) -> &str {
        self.doc.board_filename()
    }

    pub fn create_tracks(&self, tracks: &Vec<Track>) ->KiCadResult<Vec<ItemCreationResult>> {
        let mut message = CreateItems::new();
        message.header = Some(self.create_item_header()).into();
        message.items.extend(tracks.iter()
                                   .map(|t| Any::pack(&t.0).unwrap_or_default()));

        let reply = self.kicad.send_request::<_, CreateItemsResponse>(message)?;

        match reply.status.enum_value_or_default() {
            ItemRequestStatus::IRS_OK => (),
            ItemRequestStatus::IRS_DOCUMENT_NOT_FOUND => return Err(
                KiCadError::ApiError(format!("KiCad reported that the file {} is not open",
                                             self.name()))
            ),
            _ => return Err(
                // TODO: real error
                KiCadError::ApiError(String::from("unexpected item request status"))
            )
        }

        Ok(reply.created_items)
    }

    pub fn get_tracks(&self) -> KiCadResult<Vec<Track>> {
        let mut message = GetItems::new();
        message.header = Some(self.create_item_header()).into();

        let mut itemtype = ItemType::new();
        itemtype.type_ = KICAD_T::PCB_TRACE_T as i32;
        message.types.push(itemtype);

        let reply = self.kicad.send_request::<_, GetItemsResponse>(message)?;

        match reply.status.enum_value_or_default() {
            ItemRequestStatus::IRS_OK => (),
            ItemRequestStatus::IRS_DOCUMENT_NOT_FOUND => return Err(
                KiCadError::ApiError(format!("KiCad reported that the file {} is not open",
                                             self.name()))
            ),
            _ => return Err(
                // TODO: real error
                KiCadError::ApiError(String::from("unexpected item request status"))
            )
        }

        let mut tracks: Vec<Track> = vec![];

        for item in reply.items {
            let track_proto = Any::unpack::<protos::track::Track>(&item)?;

            match track_proto {
                Some(t) => tracks.push(Track(t)),
                None => return Err(KiCadError::ApiError(String::from("could not unpack track from message")))
            }
        }

        Ok(tracks)
    }

    pub fn update_tracks(&self, tracks: &Vec<Track>) ->KiCadResult<Vec<ItemUpdateResult>> {
        let mut message = UpdateItems::new();
        message.header = Some(self.create_item_header()).into();
        message.items.extend(tracks.iter()
                                   .map(|t| Any::pack(&t.0).unwrap_or_default()));

        let reply = self.kicad.send_request::<_, UpdateItemsResponse>(message)?;
        
        match reply.status.enum_value_or_default() {
            ItemRequestStatus::IRS_OK => (),
            ItemRequestStatus::IRS_DOCUMENT_NOT_FOUND => return Err(
                KiCadError::ApiError(format!("KiCad reported that the file {} is not open",
                                             self.name()))
            ),
            _ => return Err(
                // TODO: real error
                KiCadError::ApiError(String::from("unexpected item request status"))
            )
        }

        Ok(reply.updated_items)
    }

    pub fn delete_tracks(&self, tracks: &Vec<Track>) -> KiCadResult<Vec<ItemDeletionResult>> {
        let mut message = DeleteItems::new();
        message.header = Some(self.create_item_header()).into();

        for track in tracks {
            let id = track.0.id.get_or_default().clone();
            message.item_ids.push(id);
        }

        let reply = self.kicad.send_request::<_, DeleteItemsResponse>(message)?;
        Ok(reply.deleted_items)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track(protos::track::Track);

impl Track {
    pub fn start(&self) -> (Coord, Coord) {
        (self.0.start.x_nm, self.0.start.y_nm)
    }

    pub fn set_start(&mut self, (x, y): (Coord, Coord)) {
        let start = self.0.start.mut_or_insert_default();
        start.x_nm = x;
        start.y_nm = y;
    }

    pub fn end(&self) -> (Coord, Coord) {
        (self.0.end.x_nm, self.0.end.y_nm)
    }

    pub fn set_end(&mut self, (x, y): (Coord, Coord)) {
        let end = self.0.end.mut_or_insert_default();
        end.x_nm = x;
        end.y_nm = y;
    }
}