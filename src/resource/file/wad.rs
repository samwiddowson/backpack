use super::super::buffer::WadBuffer;
use super::super::parsed::{DirectoryEntry, Header, ParsedWadFile};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

pub struct WadFile {
    file: File,
}

impl WadFile {
    fn read_n_bytes(&mut self, addr: u64, n: usize) -> io::Result<WadBuffer> {
        self.file.seek(SeekFrom::Start(addr))?;
        let mut buffer = vec![0; n];
        self.file.read_exact(&mut buffer)?;
        Ok(WadBuffer { data: buffer })
    }

    fn parse_header(&mut self) -> io::Result<Header> {
        let wad_slice = self.read_n_bytes(0, 12)?;

        Ok(Header {
            identification: wad_slice.parse_magic(),
            numlumps: wad_slice.parse_u32(4),
            directory_addr: wad_slice.parse_u32(8),
        })
    }

    //TODO: consider generalising this later
    //e.g. parse_lump<Directory> or parse_lump<Header>
    //each type would "know" its own byte length based on its members
    fn parse_directory(&mut self, header: &Header) -> io::Result<Vec<DirectoryEntry>> {
        let count = header.numlumps as usize;
        let byte_len = count.checked_mul(16).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "directory length overflows")
        })?;
        let directory = self.read_n_bytes(u64::from(header.directory_addr), byte_len)?;
        let mut entries = Vec::with_capacity(count);
        for offset in (0..byte_len).step_by(16) {
            entries.push(DirectoryEntry {
                filepos: directory.parse_u32(offset),
                size: directory.parse_u32(offset + 4),
                name: directory.parse_name(offset + 8),
            });
        }
        Ok(entries)
    }

    pub fn parse(&mut self) -> io::Result<ParsedWadFile> {
        let header = self.parse_header()?;
        let directory = self.parse_directory(&header)?;
        Ok(ParsedWadFile { header, directory })
    }

    pub fn new(path: &str) -> io::Result<Self> {
        let file = File::open(path)?;
        let wad_file = WadFile { file };
        Ok(wad_file)
    }
}
