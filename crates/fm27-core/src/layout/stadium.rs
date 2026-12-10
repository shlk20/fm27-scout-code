//! The stadium table in `game_db`. The table is found by its own first rows.
//! Rows are 181 bytes through build 27.1.1; build 27.2.0 inserts a three-byte
//! field at +65, which makes the rows 184 bytes and shifts the pitch-min/max,
//! flags and inline-name offsets by three. An inline-name flag adds a counted
//! UTF-8 name to either shape.

/// One verified stadium row shape. Offsets are decimal bytes.
#[derive(Debug, Clone, Copy)]
pub struct StadiumRowLayout {
    pub row_bytes: usize,
    pub pitch_min_offset: usize,
    pub flags_offset: usize,
    pub name_length_offset: usize,
    pub name_offset: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct StadiumLayout;

impl StadiumLayout {
    pub const ORDINAL_OFFSET: usize = 0;
    pub const UID_OFFSET: usize = 4;
    pub const UID_COPY_OFFSET: usize = 8;
    pub const ZERO_BYTE_OFFSET: usize = 12;
    pub const ALL_SEATER_OFFSET: usize = 13;
    pub const EXPANSION_OFFSET: usize = 21;
    pub const OWNER_OFFSET: usize = 29;
    pub const CAPACITY_OFFSET: usize = 34;
    pub const PITCH_LENGTH_OFFSET: usize = 38;
    pub const PITCH_WIDTH_OFFSET: usize = 40;
    pub const BUILT_OFFSET: usize = 50;
    pub const REBUILT_OFFSET: usize = 54;
    pub const INLINE_NAME_FLAG: u8 = 0x10;
    pub const NAMED_ROW_EXTRA_BYTES: usize = 4;
    pub const NAME_LENGTH_RANGE: (u32, u32) = (1, 256);
    pub const LOCATOR_ROWS: usize = 12;
    pub const PITCH_LENGTH_RANGE: (u16, u16) = (900, 1_300);
    pub const CLOSING_MARKER_OFFSET: usize = 12;
    pub const CLOSING_MARKER: [u8; 5] = [0, 0, 0, 0, 1];
    pub const CLOSING_UID_OFFSET: usize = 17;

    /// Row shapes accepted by the locator, newest first. Build
    /// `27.2.0+2531741` inserts three bytes at +65; every later offset shifts
    /// by three. The locator keeps the shape whose consecutive ordinals land
    /// on the table, so an unknown row size fails instead of shifting rows.
    pub const ROW_LAYOUTS: [StadiumRowLayout; 2] = [
        StadiumRowLayout {
            row_bytes: 184,
            pitch_min_offset: 70,
            flags_offset: 159,
            name_length_offset: 161,
            name_offset: 165,
        },
        StadiumRowLayout {
            row_bytes: 181,
            pitch_min_offset: 67,
            flags_offset: 156,
            name_length_offset: 158,
            name_offset: 162,
        },
    ];
}
