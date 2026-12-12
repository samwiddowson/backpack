use super::super::buffer::WadBuffer;
use super::super::lumps::{
    DirectoryEntry, Header, ParsedWadFile, Pname, Sector, Sidedef, TextureX, Thing,
};
use super::parsers;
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
        self.parse_table(header.directory_addr, header.numlumps as usize)
    }

    fn parse_things_lump(&mut self, entry: &DirectoryEntry) -> io::Result<Vec<Thing>> {
        self.parse_table(entry.filepos, entry.size as usize)
    }

    fn parse_sectors_lump(&mut self, entry: &DirectoryEntry) -> io::Result<Vec<Sector>> {
        self.parse_table(entry.filepos, entry.size as usize)
    }

    fn parse_sidedefs_lump(&mut self, entry: &DirectoryEntry) -> io::Result<Vec<Sidedef>> {
        self.parse_table(entry.filepos, entry.size as usize)
    }

    fn parse_pnames_lump(&mut self, entry: &DirectoryEntry) -> io::Result<Vec<Pname>> {
        self.parse_table(entry.filepos, entry.size as usize)
    }

    fn parse_texturex_lump(&mut self, entry: &DirectoryEntry) -> io::Result<TextureX> {
        let wad_buffer = self.read_n_bytes(entry.filepos, entry.size as usize)?;
        Ok(parsers::parse_texturex(&wad_buffer))
    }

    pub fn parse(&mut self) -> io::Result<ParsedWadFile> {
        let header = self.parse_header()?;
        let directory = self.parse_directory(&header)?;

        let all_things_lumps = directory
            .iter()
            .filter(|entry| entry.name == "THINGS")
            .map(|entry| self.parse_things_lump(entry))
            .collect::<Vec<_>>();

        let all_sidedefs_lumps = directory
            .iter()
            .filter(|entry| entry.name == "SIDEDEFS")
            .map(|entry| self.parse_sidedefs_lump(entry))
            .collect::<Vec<_>>();

        let all_sectors_lumps = directory
            .iter()
            .filter(|entry| entry.name == "SECTORS")
            .map(|entry| self.parse_sectors_lump(entry))
            .collect::<Vec<_>>();

        let all_pnames_lumps = directory
            .iter()
            .filter(|entry| entry.name == "PNAMES")
            .map(|entry| self.parse_pnames_lump(entry))
            .collect::<Vec<_>>();

        let all_texturex_lumps = directory
            .iter()
            .filter(|entry| entry.name.starts_with("TEXTURE")) //TODO: confirm and fix if necessary
            .map(|entry| self.parse_texturex_lump(entry))
            .collect::<Vec<_>>();

        //TODO: unwrap `Result`s. If there are Errors we should report as best we can
        Ok(ParsedWadFile {
            header,
            directory,
            all_texturex_lumps: all_texturex_lumps
                .into_iter()
                .map(|result| result.unwrap())
                .collect(),
        })
    }

    pub fn new(path: &str) -> io::Result<Self> {
        let file = File::open(path)?;
        let wad_file = WadFile { file };
        Ok(wad_file)
    }
}
