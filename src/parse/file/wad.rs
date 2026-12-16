use super::identify_lump_types::identify_lump_types;
use crate::parse::buffer::WadBuffer;
use crate::parse::models::{
    DirectoryEntry, Header, LumpType, ParsedWadFile, Pname, Sector, Sidedef, TextureX, Thing,
};
use crate::parse::parsers;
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

    fn parse_texturex_lump(&mut self, entry: &DirectoryEntry) -> io::Result<TextureX> {
        let wad_buffer = self.read_n_bytes(entry.filepos, entry.size as usize)?;
        Ok(parsers::parse_texturex(&wad_buffer))
    }

    fn parse_standard_lumps<T: parsers::Parser>(
        &mut self,
        directory: &[DirectoryEntry],
        lump_name: &str,
        lump_type: &LumpType,
        skip_bytes: u64,
    ) -> io::Result<Vec<Vec<T>>> {
        let lumps = directory
            .iter()
            .filter(|entry| entry.lump_type.as_ref() == Some(lump_type) && entry.name == lump_name)
            .map(|entry| {
                let bytes = usize::try_from(entry.size).map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "lump size is negative")
                })?;
                let record_bytes = bytes.checked_sub(skip_bytes as usize).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "lump is shorter than skip_bytes",
                    )
                })?;
                let count = record_bytes / T::LEN;
                self.parse_records::<T>(entry.filepos + skip_bytes, count, T::LEN, T::parse)
            })
            .collect::<Vec<_>>();

        let lump_errors: Vec<String> = lumps
            .iter()
            .filter_map(|result| result.as_ref().err())
            .map(|err| err.to_string())
            .collect();

        if !lump_errors.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Failed to parse lumps: {}", lump_errors.join(", ")),
            ));
        }

        Ok(lumps.into_iter().map(|result| result.unwrap()).collect())
    }

    pub fn parse(&mut self) -> io::Result<ParsedWadFile> {
        let header = self.parse_header()?;
        let mut directory = self.parse_directory(&header)?;

        identify_lump_types(&mut directory)?;

        // let all_things_lumps =
        //     self.parse_standard_lumps::<Thing>(&directory, "THINGS", &LumpType::Map, 0)?;
        let all_sidedefs_lumps =
            self.parse_standard_lumps::<Sidedef>(&directory, "SIDEDEFS", &LumpType::Map, 0)?;
        let all_sectors_lumps =
            self.parse_standard_lumps::<Sector>(&directory, "SECTORS", &LumpType::Map, 0)?;
        let all_pnames_lumps =
            self.parse_standard_lumps::<Pname>(&directory, "PNAMES", &LumpType::Other, 4)?;

        let all_texturex_lumps = directory
            .iter()
            .filter(|entry| entry.name == "TEXTURE1" || entry.name == "TEXTURE2")
            .map(|entry| self.parse_texturex_lump(entry))
            .collect::<Vec<_>>();

        let all_texturex_lumps: Vec<TextureX> = all_texturex_lumps
            .into_iter()
            .map(|result| result.unwrap())
            .collect();

        Ok(ParsedWadFile {
            header,
            directory,
            all_texturex_lumps,
        })
    }

    pub fn new(path: &str) -> io::Result<Self> {
        let file = File::open(path)?;
        let wad_file = WadFile { file };
        Ok(wad_file)
    }
}
