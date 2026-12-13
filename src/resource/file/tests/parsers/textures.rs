use rstest::{fixture, rstest};

use super::super::super::parsers::parse_texturex;
use crate::resource::buffer::WadBuffer;

#[fixture]
fn textures_lump() -> WadBuffer {
    let data = include_bytes!("../../../../../test/data/TEXTURE1.lmp").to_vec();
    WadBuffer::new(data)
}

#[rstest]
fn test_parse_texturex(textures_lump: WadBuffer) {
    let texturex = parse_texturex(&textures_lump);
    assert_eq!(texturex.textures.len(), 2);
    assert_eq!(texturex.numtextures, 2);

    assert_eq!(texturex.textures[0].name, "DFPLN05");
    assert_eq!(texturex.textures[0].patches.len(), 1);
    assert_eq!(texturex.textures[0].patches[0].patch, 1);

    assert_eq!(texturex.textures[1].name, "OTECHB01");
    assert_eq!(texturex.textures[1].patches.len(), 1);
    assert_eq!(texturex.textures[1].patches[0].patch, 1);
}
