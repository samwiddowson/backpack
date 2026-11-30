use super::super::buffer::WadBuffer;
use super::super::lumps::{DirectoryEntry, Header, Pname, Sector, Sidedef, Thing};
pub trait Parser: Sized {
    const LEN: usize;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self;
}

impl Parser for Sidedef {
    const LEN: usize = 30;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        Sidedef {
            // xoffset: buffer.parse_i16(offset),
            // yoffset: buffer.parse_i16(offset + 2),
            upper_texture: buffer.parse_name(offset + 4),
            middle_texture: buffer.parse_name(offset + 6),
            lower_texture: buffer.parse_name(offset + 8),
            // sector: buffer.parse_i16(offset + 10),
        }
    }
}

impl Parser for Thing {
    const LEN: usize = 10;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        Thing {
            // x: buffer.parse_i16(offset),
            // y: buffer.parse_i16(offset + 2),
            // angle: buffer.parse_i16(offset + 4),
            thing_type: buffer.parse_i16(offset + 6),
            // flags: buffer.parse_i16(offset + 8),
        }
    }
}

impl Parser for Sector {
    const LEN: usize = 26;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        Sector {
            // floor_height: buffer.parse_i16(offset),
            // ceiling_height: buffer.parse_i16(offset + 2),
            floor_texture: buffer.parse_name(offset + 4),
            ceiling_texture: buffer.parse_name(offset + 12),
            // light_level: buffer.parse_i16(offset + 20),
            // special: buffer.parse_i16(offset + 22),
            // tag: buffer.parse_i16(offset + 24),
        }
    }
}

impl Parser for Pname {
    const LEN: usize = 8;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        Pname {
            name_p: buffer.parse_name(offset),
        }
    }
}

impl Parser for Header {
    const LEN: usize = 12;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        Header {
            identification: buffer.parse_magic(offset),
            numlumps: buffer.parse_u32(offset + 4),
            directory_addr: buffer.parse_u32(offset + 8),
        }
    }
}

impl Parser for DirectoryEntry {
    const LEN: usize = 16;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        DirectoryEntry {
            filepos: buffer.parse_u32(offset),
            size: buffer.parse_u32(offset + 4),
            name: buffer.parse_name(offset + 8),
        }
    }
}
