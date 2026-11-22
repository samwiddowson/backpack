use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

struct Header {
    identification: String,
    numlumps: u32,
    directory_addr: u32,
}

struct DirectoryEntry {
    filepos: u32,
    size: u32,
    name: String,
}

struct WadBuffer {
    data: Vec<u8>,
}

impl WadBuffer {
    fn parse_u32(&self, offset: usize) -> u32 {
        let bytes: [u8; 4] = self.data[offset..offset + 4].try_into().unwrap();
        u32::from_le_bytes(bytes)
    }

    fn parse_name(&self, offset: usize) -> String {
        let bytes = &self.data[offset..offset + 8];
        std::str::from_utf8(bytes).unwrap_or("????").to_string()
    }
}

fn read_n_bytes(mut file: &File, addr: u64, n: usize) -> io::Result<WadBuffer> {
    file.seek(SeekFrom::Start(addr))?;
    let mut buffer = vec![0; n];
    file.read_exact(&mut buffer)?;
    Ok(WadBuffer { data: buffer })
}

fn open_file(file_path: &str) -> io::Result<File> {
    File::open(file_path)
}

fn parse_header(wad_slice: &WadBuffer) -> Header {
    Header {
        identification: wad_slice.parse_name(0),
        numlumps: wad_slice.parse_u32(4),
        directory_addr: wad_slice.parse_u32(8),
    }
}

fn parse_directory(buf: &WadBuffer, numlumps: u32) -> Vec<DirectoryEntry> {
    let mut entries = Vec::<DirectoryEntry>::with_capacity(numlumps as usize);
    for i in 0..numlumps as usize {
        let base_offset = 16 * i;
        entries.push(DirectoryEntry {
            filepos: buf.parse_u32(base_offset),
            size: buf.parse_u32(base_offset + 4),
            name: buf.parse_name(base_offset + 8),
        });
    }
    entries
}

fn count_one(mut counts: HashMap<String, u32>, key: String) {
    if counts.contains_key(&key) {
        let c = counts.get_mut(&key);
        if let Some(c) = c {
            *c += 1;
        }
    } else {
        counts.insert(key, 1);
    }
}

fn main() -> io::Result<()> {
    let file = open_file("testdata/lumpmap.wad")?;
    let header_buf = read_n_bytes(&file, 0, 12)?;

    let header = parse_header(&header_buf);
    println!("identification: {}", header.identification);
    println!("num_lumps: {}", header.numlumps);
    println!("directory_addr: {}", header.directory_addr);

    let directory_buf = read_n_bytes(
        &file,
        header.directory_addr as u64,
        (16 * header.numlumps) as usize,
    )
    .expect("Failed to read WAD directory");

    let directory = parse_directory(&directory_buf, header.numlumps);

    for (i, entry) in directory.iter().enumerate() {
        println!(
            "Directory entry {}: filepos: {}, size: {}, name: {} ",
            i, entry.filepos, entry.size, entry.name
        );
    }

    let mut counts = HashMap::<String, u32>::new();

    Ok(())
}
