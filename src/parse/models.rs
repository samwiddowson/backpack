#[derive(Debug)]
pub struct Header {
    pub identification: String,
    pub numlumps: i32,
    pub directory_addr: u64,
}

#[derive(Debug)]
pub struct DirectoryEntry {
    pub filepos: u64,
    pub size: i32,
    pub name: String,
    pub lump_type: Option<LumpType>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum LumpType {
    Flat,
    // Sprite,
    Patch,
    Map,
    Marker,
    Other,
}

#[derive(Debug)]
pub struct ParsedWadFile {
    pub header: Header,
    pub directory: Vec<DirectoryEntry>,
    pub all_texturex_lumps: Vec<TextureX>,
}

#[derive(Debug)]
pub struct Sidedef {
    // pub xoffset: i16,
    // pub yoffset: i16,
    pub upper_texture: String,
    pub middle_texture: String,
    pub lower_texture: String,
    // pub sector: i16,
}

#[derive(Debug)]
pub struct Sector {
    // pub floor_height: i16,
    // pub ceiling_height: i16,
    pub floor_texture: String,
    pub ceiling_texture: String,
    // pub light_level: i16,
    // pub special: i16,
    // pub tag: i16,
}

#[derive(Debug)]
pub struct Thing {
    // pub x: i16,
    // pub y: i16,
    // pub angle: i16,
    pub thing_type: i16,
    // pub flags: i16,
}

#[derive(Debug)]
pub struct Pname {
    pub name_p: String,
}

#[derive(Debug)]
pub struct TextureX {
    pub numtextures: i32,
    // pub offsets: Vec<i32>,
    pub textures: Vec<Texture>,
}

#[derive(Debug)]
pub struct Texture {
    pub name: String,
    // pub masked: i16,
    // pub width: i16,
    // pub height: i16,
    // pub columndirectory: i32,
    // pub patchcount: i16,
    pub patches: Vec<TexturePatch>,
}

#[derive(Debug)]
pub struct TexturePatch {
    // pub originx: i16,
    // pub originy: i16,
    pub patch: i16,
    // pub stepdir: i16,
    // pub colormap: i16,
}
