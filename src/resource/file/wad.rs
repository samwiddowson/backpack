use super::super::buffer::WadBuffer;
use super::super::lumps::{DirectoryEntry, Header, ParsedWadFile};
use super::parsers;
use super::parsers::Parser;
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

    fn parse_records<T>(
        &mut self,
        addr: u64,
        count: usize,
        stride: usize,
        parse_one: impl Fn(&WadBuffer, usize) -> T,
    ) -> io::Result<Vec<T>> {
        let byte_len = count
            .checked_mul(stride)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "record length overflows"))?;
        let buf = self.read_n_bytes(addr, byte_len)?;
        let mut records = Vec::with_capacity(count);
        for offset in (0..byte_len).step_by(stride) {
            records.push(parse_one(&buf, offset));
        }
        Ok(records)
    }

    fn parse_table<T: parsers::Parser>(&mut self, addr: u64, count: usize) -> io::Result<Vec<T>> {
        self.parse_records(addr, count, T::LEN, T::parse)
    }

    fn parse_header(&mut self) -> io::Result<Header> {
        Ok(self.parse_table(0, 1)?.remove(0))
    }

    fn parse_directory(&mut self, header: &Header) -> io::Result<Vec<DirectoryEntry>> {
        self.parse_table(u64::from(header.directory_addr), header.numlumps as usize)
    }

    //TODO: consider generalising this later
    //e.g. parse_lump<Directory> or parse_lump<Header>
    //each type would "know" its own byte length based on its members
    // fn parse_directory(&mut self, header: &Header) -> io::Result<Vec<DirectoryEntry>> {
    //     let count = header.numlumps as usize;
    //     let byte_len = count.checked_mul(16).ok_or_else(|| {
    //         io::Error::new(io::ErrorKind::InvalidData, "directory length overflows")
    //     })?;
    //     let directory = self.read_n_bytes(u64::from(header.directory_addr), byte_len)?;
    //     let mut entries = Vec::with_capacity(count);
    //     for offset in (0..byte_len).step_by(16) {
    //         entries.push(DirectoryEntry {
    //             filepos: directory.parse_u32(offset),
    //             size: directory.parse_u32(offset + 4),
    //             name: directory.parse_name(offset + 8),
    //         });
    //     }
    //     Ok(entries)
    // }
    //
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
