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
