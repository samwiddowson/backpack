use rstest::{fixture, rstest};

use super::super::super::super::lumps::Sidedef;
use super::super::super::parsers::Parser;
use crate::resource::buffer::WadBuffer;

#[fixture]
fn sidedefs() -> Vec<WadBuffer> {
    let data = include_bytes!("../../../../../test/data/SIDEDEFS.lmp");
    vec![
        WadBuffer::new(data[..30].to_vec()),
        WadBuffer::new(data[30..60].to_vec()),
        WadBuffer::new(data[60..90].to_vec()),
        WadBuffer::new(data[90..120].to_vec()),
        WadBuffer::new(data[120..150].to_vec()),
        WadBuffer::new(data[150..180].to_vec()),
    ]
}

#[rstest]
fn test_parse_sidedefs(sidedefs: Vec<WadBuffer>) {
    assert_eq!(sidedefs.len(), 6);

    let sidedef = Sidedef::parse(&sidedefs[0], 0);
    assert_eq!(sidedef.upper_texture, "-");
    assert_eq!(sidedef.lower_texture, "-");
    assert_eq!(sidedef.middle_texture, "STARTAN1");

    let sidedef = Sidedef::parse(&sidedefs[1], 0);
    assert_eq!(sidedef.upper_texture, "-");
    assert_eq!(sidedef.lower_texture, "-");
    assert_eq!(sidedef.middle_texture, "STARTAN1");

    let sidedef = Sidedef::parse(&sidedefs[2], 0);
    assert_eq!(sidedef.upper_texture, "-");
    assert_eq!(sidedef.lower_texture, "-");
    assert_eq!(sidedef.middle_texture, "STARTAN1");

    let sidedef = Sidedef::parse(&sidedefs[3], 0);
    assert_eq!(sidedef.upper_texture, "-");
    assert_eq!(sidedef.lower_texture, "BIGDOOR1");
    assert_eq!(sidedef.middle_texture, "STARTAN1");

    let sidedef = Sidedef::parse(&sidedefs[4], 0);
    assert_eq!(sidedef.upper_texture, "-");
    assert_eq!(sidedef.lower_texture, "ASHWALL");
    assert_eq!(sidedef.middle_texture, "-");

    let sidedef = Sidedef::parse(&sidedefs[5], 0);
    assert_eq!(sidedef.upper_texture, "BROWNGRN");
    assert_eq!(sidedef.lower_texture, "COMPSPAN");
    assert_eq!(sidedef.middle_texture, "-");
}
