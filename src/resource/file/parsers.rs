use super::super::buffer::WadBuffer;
use super::super::lumps::{DirectoryEntry, Header};
pub trait Parser: Sized {
    const LEN: usize;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self;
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
