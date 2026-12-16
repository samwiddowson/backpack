use super::buffer::WadBuffer;
use super::models::{
    DirectoryEntry, Header, Pname, Sector, Sidedef, Texture, TexturePatch, TextureX, Thing,
};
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
            lower_texture: buffer.parse_name(offset + 12),
            middle_texture: buffer.parse_name(offset + 20),
            // sector: buffer.parse_i16(offset + 28),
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
        let directory_addr =
            u64::try_from(buffer.parse_i32(offset + 8)).expect("directory_addr value is negative");
        Header {
            identification: buffer.parse_magic(offset),
            numlumps: buffer.parse_i32(offset + 4),
            directory_addr,
        }
    }
}

impl Parser for DirectoryEntry {
    const LEN: usize = 16;
    fn parse(buffer: &WadBuffer, offset: usize) -> Self {
        let filepos = u64::try_from(buffer.parse_i32(offset)).expect("filepos value is negative");
        DirectoryEntry {
            filepos,
            size: buffer.parse_i32(offset + 4),
            name: buffer.parse_name(offset + 8),
            lump_type: None,
        }
    }
}

pub fn parse_texturex(buffer: &WadBuffer) -> TextureX {
    let numtextures = buffer.parse_i32(0);
    let offsets = (0..numtextures)
        .map(|i| buffer.parse_i32(4 + i as usize * 4))
        .collect::<Vec<_>>();
    let textures: Vec<Texture> = offsets
        .iter()
        .map(|off| parse_texture(buffer, *off as usize))
        .collect();

    TextureX {
        numtextures,
        // offsets,
        textures,
    }
}

fn parse_texture(buffer: &WadBuffer, offset: usize) -> Texture {
    let patchcount = buffer.parse_i16(offset + 20);
    let patches: Vec<TexturePatch> = (0..patchcount)
        .map(|i| parse_patch(buffer, offset + 22 + i as usize * 10))
        .collect();

    Texture {
        name: buffer.parse_name(offset),
        // masked: buffer.parse_i32(offset + 8),
        // width: buffer.parse_i16(offset + 12),
        // height: buffer.parse_i16(offset + 14),
        // columndirectory: buffer.parse_i32(offset + 16),
        // patchcount,
        patches,
    }
}

fn parse_patch(buffer: &WadBuffer, offset: usize) -> TexturePatch {
    TexturePatch {
        // originx: buffer.parse_i16(offset),
        // originy: buffer.parse_i16(offset + 2),
        patch: buffer.parse_i16(offset + 4),
        // stepdir: buffer.parse_i16(offset + 6),
        // colormap: buffer.parse_i16(offset + 8),
    }
}

pub fn parse_pnames(buffer: &WadBuffer) -> Vec<Pname> {
    let nummappatches = buffer.parse_i32(0);
    (0..nummappatches)
        .map(|i| Pname::parse(buffer, 4 + i as usize * 8))
        .collect()
}
