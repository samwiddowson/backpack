#[derive(Debug)]
pub struct Header {
    pub identification: String,
    pub numlumps: u32,
    pub directory_addr: u32,
}

#[derive(Debug)]
pub struct DirectoryEntry {
    pub filepos: u32,
    pub size: u32,
    pub name: String,
}

#[derive(Debug)]
pub struct ParsedWadFile {
    pub header: Header,
    pub directory: Vec<DirectoryEntry>,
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

pub struct TexturePatch {
    pub originx: i16,
    pub originy: i16,
    pub patch_num: i16,
    pub stepdir: i16,
    pub colormap: i16,
}

pub struct Texture {
    pub name: String,
    pub masked: i16,
    pub width: i16,
    pub height: i16,
    pub columndirectory: u32,
    pub patchcount: i16,
    pub patches: Vec<TexturePatch>,
}
