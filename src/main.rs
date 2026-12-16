use backpack::{ParsedWadFile, WadFile};
use std::io;

fn main() -> io::Result<()> {
    let mut wad_file = WadFile::new("test/data/lumpmap.wad")?;
    let parsed_wad_file = wad_file.parse()?;

    println!("{:?}", parsed_wad_file);

    Ok(())
}
