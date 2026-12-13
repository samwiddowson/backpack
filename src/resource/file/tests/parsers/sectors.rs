use rstest::{fixture, rstest};

use super::super::super::super::lumps::Sector;
use super::super::super::parsers::Parser;
use crate::resource::buffer::WadBuffer;

#[fixture]
fn sectors() -> Vec<WadBuffer> {
    let data = include_bytes!("../../../../../test/data/SECTORS.lmp");
    vec![
        WadBuffer::new(data[..26].to_vec()),
        WadBuffer::new(data[26..52].to_vec()),
    ]
}

#[rstest]
fn test_parse_sectors(sectors: Vec<WadBuffer>) {
    let sector = Sector::parse(&sectors[0], 0);
    assert_eq!(sector.floor_texture, "FLOOR0_1");
    assert_eq!(sector.ceiling_texture, "CEIL4_2");

    let sector = Sector::parse(&sectors[1], 0);
    assert_eq!(sector.floor_texture, "NUKAGE1");
    assert_eq!(sector.ceiling_texture, "CEIL1_1");
}
