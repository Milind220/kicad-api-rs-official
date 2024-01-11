use enum_as_inner::EnumAsInner;
use num_traits::FromPrimitive;
use protobuf::{EnumOrUnknown, well_known_types::any::Any};

use crate::{Coord, KiCad, KiCadError, KiCadResult};
use crate::protos::{base_types::*, board_types, editor_commands::*};

use crate::enums::*;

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
        self.check_item_request_status(&reply.status)?;

        Ok(reply.created_items)
    }

    fn unpack_any(any: &Any) -> KiCadResult<BoardItem> {
        match any.type_url.as_str() {
            "type.googleapis.com/kiapi.board.types.Track" =>
                    Ok(BoardItem::Track(Track(Any::unpack::<board_types::Track>(&any)?.unwrap()))),
            "type.googleapis.com/kiapi.board.types.Arc" =>
                    Ok(BoardItem::ArcTrack(ArcTrack(Any::unpack::<board_types::Arc>(&any)?.unwrap()))),
            "type.googleapis.com/kiapi.board.types.Via" =>
                    Ok(BoardItem::Via(Via(Any::unpack::<board_types::Via>(&any)?.unwrap()))),
            _ => Err(KiCadError::ApiError(format!("unknown type: {}", any.type_url.as_str())))
        }
    }

    pub fn get_items(&self) -> KiCadResult<Vec<BoardItem>> {
        let mut message = GetItems::new();
        message.header = Some(self.create_item_header()).into();

        let mut itemtype = ItemType::new();
        itemtype.type_ = KICAD_T::PCB_TRACE_T as i32;
        message.types.push(itemtype);

        let reply = self.kicad.send_request::<_, GetItemsResponse>(message)?;
        self.check_item_request_status(&reply.status)?;

        let mut items: Vec<BoardItem> = vec![];

        for item in reply.items {
            items.push(Self::unpack_any(&item)?)
        }

        Ok(items)
    }

    pub fn get_tracks(&self) -> KiCadResult<Vec<Track>> {
        // TODO lots of copying here?
        Ok(self.get_items()?.into_iter()
               .filter(|i| matches!(i, BoardItem::Track(_)))
               .map(|i| i.into_track().unwrap())
               .collect())
    }

    pub fn update_tracks(&self, tracks: &Vec<Track>) ->KiCadResult<Vec<ItemUpdateResult>> {
        let mut message = UpdateItems::new();
        message.header = Some(self.create_item_header()).into();
        message.items.extend(tracks.iter()
                                   .map(|t| Any::pack(&t.0).unwrap_or_default()));

        let reply = self.kicad.send_request::<_, UpdateItemsResponse>(message)?;
        self.check_item_request_status(&reply.status)?;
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
        self.check_item_request_status(&reply.status)?;
        Ok(reply.deleted_items)
    }

    fn check_item_request_status(&self, r: &EnumOrUnknown<ItemRequestStatus>) -> KiCadResult<()> {
        match r.enum_value_or_default() {
            ItemRequestStatus::IRS_OK => Ok(()),
            ItemRequestStatus::IRS_DOCUMENT_NOT_FOUND => Err(
                KiCadError::ApiError(format!("KiCad reported that the file {} is not open",
                                             self.name()))
            ),
            _ => Err(
                // TODO: real error
                KiCadError::ApiError(String::from("unexpected item request status"))
            )
        }
    }
}

#[derive(Debug, EnumAsInner)]
pub enum BoardItem {
    Track(Track),
    ArcTrack(ArcTrack),
    Via(Via)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track(board_types::Track);

impl Track {
    pub fn new() -> Self {
        Track(board_types::Track::new())
    }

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

    pub fn width(&self) -> Coord {
        self.0.width.get_or_default().length_nm
    }

    pub fn locked(&self) -> bool {
        self.0.locked.enum_value_or_default() == LockedState::LS_LOCKED
    }

    pub fn layer(&self) -> PCB_LAYER_ID {
        FromPrimitive::from_i32(self.0.layer.layer_id).unwrap_or(PCB_LAYER_ID::F_Cu)
    }

    pub fn net(&self) -> &Net {
        self.0.net.get_or_default()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArcTrack(board_types::Arc);

impl ArcTrack {
    pub fn new() -> Self {
        ArcTrack(board_types::Arc::new())
    }

    pub fn start(&self) -> (Coord, Coord) {
        (self.0.start.x_nm, self.0.start.y_nm)
    }

    pub fn set_start(&mut self, (x, y): (Coord, Coord)) {
        let start = self.0.start.mut_or_insert_default();
        start.x_nm = x;
        start.y_nm = y;
    }

    pub fn mid(&self) -> (Coord, Coord) {
        (self.0.mid.x_nm, self.0.mid.y_nm)
    }

    pub fn set_mid(&mut self, (x, y): (Coord, Coord)) {
        let mid = self.0.mid.mut_or_insert_default();
        mid.x_nm = x;
        mid.y_nm = y;
    }

    pub fn end(&self) -> (Coord, Coord) {
        (self.0.end.x_nm, self.0.end.y_nm)
    }

    pub fn set_end(&mut self, (x, y): (Coord, Coord)) {
        let end = self.0.end.mut_or_insert_default();
        end.x_nm = x;
        end.y_nm = y;
    }

    pub fn width(&self) -> Coord {
        self.0.width.get_or_default().length_nm
    }

    pub fn locked(&self) -> bool {
        self.0.locked.enum_value_or_default() == LockedState::LS_LOCKED
    }

    pub fn layer(&self) -> PCB_LAYER_ID {
        FromPrimitive::from_i32(self.0.layer.layer_id).unwrap_or(PCB_LAYER_ID::F_Cu)
    }

    pub fn net(&self) -> &Net {
        self.0.net.get_or_default()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Via(board_types::Via);

impl Via {
    pub fn new() -> Self {
        Via(board_types::Via::new())
    }

    pub fn position(&self) -> (Coord, Coord) {
        (self.0.position.x_nm, self.0.position.y_nm)
    }

    pub fn set_position(&mut self, (x, y): (Coord, Coord)) {
        let position = self.0.position.mut_or_insert_default();
        position.x_nm = x;
        position.y_nm = y;
    }

    pub fn pad_diameter(&self) -> Coord {
        self.0.pad_diameter.get_or_default().length_nm
    }

    pub fn drill_diameter(&self) -> Coord {
        self.0.drill_diameter.get_or_default().length_nm
    }

    pub fn locked(&self) -> bool {
        self.0.locked.enum_value_or_default() == LockedState::LS_LOCKED
    }

    pub fn pad_stack(&self) -> &board_types::PadStack {
        self.0.pad_stack.get_or_default()
    }

    pub fn net(&self) -> &Net {
        self.0.net.get_or_default()
    }
}
