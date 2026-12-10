//! Stadium table in `game_db`.
//!
//! The save stores capacities, pitch dimensions, dates and an owner club index.
//! It does not store a direct club -> ground pointer, so this module exposes
//! ownership only; home-ground use would require the fixture calendar.

use std::collections::{HashMap, HashSet};

use crate::bytes::find_bytes;
use crate::clubs::ClubIndex;
use crate::layout::{
    MISSING_U32, StadiumLayout, StadiumRowLayout, decode_date, read_u8, read_u16, read_u32,
};
use crate::model::Stadium;
use crate::stadium_names;

#[derive(Debug, Clone, Default)]
pub struct StadiumIndex {
    pub stadiums: Vec<Stadium>,
    pub row_offsets: HashMap<u32, usize>,
    position_by_uid: HashMap<u32, usize>,
}

impl StadiumIndex {
    pub fn stadium(&self, uid: u32) -> Option<&Stadium> {
        self.position_by_uid
            .get(&uid)
            .and_then(|position| self.stadiums.get(*position))
    }

    pub fn row_offset(&self, uid: u32) -> Option<usize> {
        self.row_offsets.get(&uid).copied()
    }

    /// Fill names for rows the database could not name, using references read
    /// from the save. A stored or database name is never overwritten.
    pub fn apply_name_refs(&mut self, references: &HashMap<usize, String>) {
        for (row_index, stadium) in self.stadiums.iter_mut().enumerate() {
            if stadium.name.is_none() {
                if let Some(name) = references.get(&row_index) {
                    stadium.name = Some(name.clone());
                }
            }
        }
    }
}

/// Read the stadium table. Returns an empty index when the table cannot be located;
/// callers that need editing should treat that as an error.
pub fn read_stadium_index(game_db: &[u8], club_index: &ClubIndex) -> StadiumIndex {
    let Some((head, layout)) = locate_stadium_table(game_db) else {
        return StadiumIndex::default();
    };
    let mut stadiums = Vec::new();
    let mut row_offsets = HashMap::new();
    let mut position_by_uid = HashMap::new();
    let mut seen = HashSet::new();
    let mut row_offset = head;
    let mut ordinal = 1u32;
    while !reached_table_end(game_db, row_offset, ordinal) {
        if !row_heads_at(game_db, row_offset, ordinal) {
            break;
        }
        let Some((mut stadium, row_length)) = decode_row(game_db, row_offset, club_index, layout)
        else {
            break;
        };
        if !seen.insert(stadium.uid) {
            break;
        }
        stadium.owner_club_name = stadium
            .owner_club_uid
            .and_then(|uid| club_index.club(uid))
            .map(|club| club.name.clone());
        row_offsets.insert(stadium.uid, row_offset);
        position_by_uid.insert(stadium.uid, stadiums.len());
        stadiums.push(stadium);
        row_offset += row_length;
        ordinal += 1;
    }
    StadiumIndex {
        stadiums,
        row_offsets,
        position_by_uid,
    }
}

fn locate_stadium_table(game_db: &[u8]) -> Option<(usize, StadiumRowLayout)> {
    let needle = 1u32.to_le_bytes();
    let mut search_from = 0usize;
    while let Some(relative) = find_bytes(&game_db[search_from..], &needle) {
        let candidate = search_from + relative;
        search_from = candidate + 1;
        for layout in StadiumLayout::ROW_LAYOUTS {
            if table_starts_here(game_db, candidate, layout) {
                return Some((candidate, layout));
            }
        }
    }
    None
}

fn table_starts_here(game_db: &[u8], head: usize, layout: StadiumRowLayout) -> bool {
    (0..StadiumLayout::LOCATOR_ROWS)
        .all(|step| row_heads_at(game_db, head + step * layout.row_bytes, (step + 1) as u32))
}

fn row_heads_at(game_db: &[u8], row_offset: usize, expected: u32) -> bool {
    let Some(ordinal) = read_u32(game_db, row_offset + StadiumLayout::ORDINAL_OFFSET) else {
        return false;
    };
    let Some(uid) = read_u32(game_db, row_offset + StadiumLayout::UID_OFFSET) else {
        return false;
    };
    let Some(uid_copy) = read_u32(game_db, row_offset + StadiumLayout::UID_COPY_OFFSET) else {
        return false;
    };
    ordinal == expected
        && uid == uid_copy
        && read_u8(game_db, row_offset + StadiumLayout::ZERO_BYTE_OFFSET) == Some(0)
}

fn decode_row(
    game_db: &[u8],
    row_offset: usize,
    club_index: &ClubIndex,
    layout: StadiumRowLayout,
) -> Option<(Stadium, usize)> {
    let flags = read_u8(game_db, row_offset + layout.flags_offset)?;
    let mut row_length = layout.row_bytes;
    let mut inline_name = None;
    if flags & StadiumLayout::INLINE_NAME_FLAG != 0 {
        let length = read_u32(game_db, row_offset + layout.name_length_offset)?;
        let (lowest, highest) = StadiumLayout::NAME_LENGTH_RANGE;
        if !(lowest..=highest).contains(&length) {
            return None;
        }
        let start = row_offset + layout.name_offset;
        let end = start.checked_add(length as usize)?;
        let text = std::str::from_utf8(game_db.get(start..end)?).ok()?;
        inline_name = Some(text.to_owned());
        row_length = layout
            .row_bytes
            .checked_add(StadiumLayout::NAMED_ROW_EXTRA_BYTES)?
            .checked_add(length as usize)?;
        if row_offset.checked_add(row_length)? > game_db.len() {
            return None;
        }
    }
    let uid = read_u32(game_db, row_offset + StadiumLayout::UID_OFFSET)?.checked_add(1)?;
    let name = inline_name.or_else(|| stadium_names::name_for_uid(uid).map(str::to_owned));
    let all_seater_capacity = read_u32(game_db, row_offset + StadiumLayout::ALL_SEATER_OFFSET)?;
    let expansion_capacity = read_u32(game_db, row_offset + StadiumLayout::EXPANSION_OFFSET)?;
    let capacity =
        read_u32(game_db, row_offset + StadiumLayout::CAPACITY_OFFSET).filter(|value| *value != 0);
    let owner_index = read_u32(game_db, row_offset + StadiumLayout::OWNER_OFFSET)
        .filter(|value| *value != MISSING_U32);
    let owner_club_uid = owner_index.and_then(|index| club_index.uid_by_index.get(&index).copied());
    let stadium = Stadium {
        uid,
        name,
        all_seater_capacity,
        expansion_capacity,
        capacity,
        owner_club_uid,
        owner_club_name: None,
        pitch_length_dm: read_u16(game_db, row_offset + StadiumLayout::PITCH_LENGTH_OFFSET)?,
        pitch_width_dm: read_u16(game_db, row_offset + StadiumLayout::PITCH_WIDTH_OFFSET)?,
        pitch_min_length_dm: read_u16(game_db, row_offset + layout.pitch_min_offset)?,
        pitch_min_width_dm: read_u16(game_db, row_offset + layout.pitch_min_offset + 2)?,
        pitch_max_length_dm: read_u16(game_db, row_offset + layout.pitch_min_offset + 4)?,
        pitch_max_width_dm: read_u16(game_db, row_offset + layout.pitch_min_offset + 6)?,
        built_date: decode_date(game_db, row_offset + StadiumLayout::BUILT_OFFSET)
            .map(|date| date.format("%Y-%m-%d").to_string()),
        rebuilt_date: decode_date(game_db, row_offset + StadiumLayout::REBUILT_OFFSET)
            .map(|date| date.format("%Y-%m-%d").to_string()),
    };
    Some((stadium, row_length))
}

fn reached_table_end(game_db: &[u8], row_offset: usize, expected_ordinal: u32) -> bool {
    let Some(ordinal) = read_u32(game_db, row_offset + StadiumLayout::ORDINAL_OFFSET) else {
        return false;
    };
    let Some(uid) = read_u32(game_db, row_offset + StadiumLayout::UID_OFFSET) else {
        return false;
    };
    let Some(uid_copy) = read_u32(game_db, row_offset + StadiumLayout::UID_COPY_OFFSET) else {
        return false;
    };
    let marker_start = row_offset + StadiumLayout::CLOSING_MARKER_OFFSET;
    let marker_end = marker_start + StadiumLayout::CLOSING_MARKER.len();
    let uid_start = row_offset + StadiumLayout::CLOSING_UID_OFFSET;
    ordinal == expected_ordinal
        && uid_copy == uid
        && game_db.get(marker_start..marker_end) == Some(&StadiumLayout::CLOSING_MARKER)
        && read_u32(game_db, uid_start) == Some(uid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_row(
        bytes: &mut Vec<u8>,
        layout: StadiumRowLayout,
        ordinal: u32,
        stored_uid: u32,
        name: Option<&str>,
    ) {
        let start = bytes.len();
        bytes.resize(start + layout.row_bytes, 0);
        bytes[start..start + 4].copy_from_slice(&ordinal.to_le_bytes());
        bytes[start + 4..start + 8].copy_from_slice(&stored_uid.to_le_bytes());
        bytes[start + 8..start + 12].copy_from_slice(&stored_uid.to_le_bytes());
        bytes[start + StadiumLayout::ALL_SEATER_OFFSET..][..4]
            .copy_from_slice(&30_000u32.to_le_bytes());
        bytes[start + StadiumLayout::EXPANSION_OFFSET..][..4]
            .copy_from_slice(&1_500u32.to_le_bytes());
        bytes[start + StadiumLayout::OWNER_OFFSET..][..4]
            .copy_from_slice(&MISSING_U32.to_le_bytes());
        bytes[start + StadiumLayout::CAPACITY_OFFSET..][..4]
            .copy_from_slice(&28_000u32.to_le_bytes());
        bytes[start + StadiumLayout::PITCH_LENGTH_OFFSET..][..2]
            .copy_from_slice(&1_050u16.to_le_bytes());
        bytes[start + StadiumLayout::PITCH_WIDTH_OFFSET..][..2]
            .copy_from_slice(&680u16.to_le_bytes());
        let pitch = start + layout.pitch_min_offset;
        bytes[pitch..pitch + 8]
            .copy_from_slice(&[1000u16, 600, 1200, 900].map(u16::to_le_bytes).concat());
        if let Some(name) = name {
            let row_length = layout.row_bytes + StadiumLayout::NAMED_ROW_EXTRA_BYTES + name.len();
            bytes.resize(start + row_length, 0);
            bytes[start + layout.flags_offset] = StadiumLayout::INLINE_NAME_FLAG;
            bytes[start + layout.name_length_offset..][..4]
                .copy_from_slice(&(name.len() as u32).to_le_bytes());
            let name_start = start + layout.name_offset;
            bytes[name_start..name_start + name.len()].copy_from_slice(name.as_bytes());
        }
    }

    fn push_table_end(bytes: &mut Vec<u8>, layout: StadiumRowLayout, ordinal: u32, uid: u32) {
        let start = bytes.len();
        bytes.resize(start + layout.row_bytes, 0);
        bytes[start..start + 4].copy_from_slice(&ordinal.to_le_bytes());
        bytes[start + 4..start + 8].copy_from_slice(&uid.to_le_bytes());
        bytes[start + 8..start + 12].copy_from_slice(&uid.to_le_bytes());
        bytes[start + StadiumLayout::CLOSING_MARKER_OFFSET..][..5]
            .copy_from_slice(&StadiumLayout::CLOSING_MARKER);
        bytes[start + StadiumLayout::CLOSING_UID_OFFSET..][..4].copy_from_slice(&uid.to_le_bytes());
    }

    fn synthetic_table(layout: StadiumRowLayout) -> Vec<u8> {
        let mut bytes = Vec::new();
        for step in 0..12u32 {
            push_row(&mut bytes, layout, step + 1, 100 + step, None);
        }
        push_row(&mut bytes, layout, 13, 112, Some("Test Ground"));
        push_table_end(&mut bytes, layout, 14, 112);
        bytes
    }

    #[test]
    fn reads_every_verified_stadium_row_shape() {
        for layout in StadiumLayout::ROW_LAYOUTS {
            let game_db = synthetic_table(layout);
            let index = read_stadium_index(&game_db, &ClubIndex::default());
            assert_eq!(index.stadiums.len(), 13, "row bytes {}", layout.row_bytes);
            let first = &index.stadiums[0];
            assert_eq!(first.uid, 101);
            assert_eq!(first.all_seater_capacity, 30_000);
            assert_eq!(first.expansion_capacity, 1_500);
            assert_eq!(first.capacity, Some(28_000));
            assert_eq!(first.pitch_length_dm, 1_050);
            assert_eq!(first.pitch_width_dm, 680);
            assert_eq!(first.pitch_min_length_dm, 1_000);
            assert_eq!(first.pitch_min_width_dm, 600);
            assert_eq!(first.pitch_max_length_dm, 1_200);
            assert_eq!(first.pitch_max_width_dm, 900);
            let named = &index.stadiums[12];
            assert_eq!(named.uid, 113);
            assert_eq!(named.name.as_deref(), Some("Test Ground"));
            assert!(index.row_offset(113).is_some());
        }
    }

    #[test]
    fn rejects_a_row_table_whose_stride_does_not_match_a_verified_shape() {
        let mut game_db = synthetic_table(StadiumLayout::ROW_LAYOUTS[1]);
        // Break the second row's ordinal so neither stride matches.
        let broken = StadiumLayout::ROW_LAYOUTS[1].row_bytes;
        game_db[broken..broken + 4].copy_from_slice(&99u32.to_le_bytes());
        let index = read_stadium_index(&game_db, &ClubIndex::default());
        assert!(index.stadiums.is_empty());
    }
}
