mod resource;
use resource::WadFile;
use std::io;

// fn count_one(mut counts: HashMap<String, u32>, key: String) {
//     if counts.contains_key(&key) {
//         let c = counts.get_mut(&key);
//         if let Some(c) = c {
//             *c += 1;
//         }
//     } else {
//         counts.insert(key, 1);
//     }
// }

fn main() -> io::Result<()> {
    let mut wad_file = WadFile::new("testdata/lumpmap.wad")?;
    let parsed_wad_file = wad_file.parse()?;

    println!("{:?}", parsed_wad_file);

    Ok(())
}
