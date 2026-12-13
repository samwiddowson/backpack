use rstest::{fixture, rstest};

use super::super::super::super::lumps::Thing;
use super::super::super::parsers::Parser;
use crate::resource::buffer::WadBuffer;

#[fixture]
fn things() -> Vec<WadBuffer> {
    let data = include_bytes!("../../../../../test/data/THINGS.lmp");
    vec![
        WadBuffer::new(data[..10].to_vec()),
        WadBuffer::new(data[10..20].to_vec()),
        WadBuffer::new(data[20..].to_vec()),
    ]
}

#[rstest]
fn test_parse_things(things: Vec<WadBuffer>) {
    assert_eq!(things.len(), 3);

    let thing = Thing::parse(&things[0], 0);
    assert_eq!(thing.thing_type, 1);

    let thing = Thing::parse(&things[1], 0);
    assert_eq!(thing.thing_type, 2001);

    let thing = Thing::parse(&things[2], 0);
    assert_eq!(thing.thing_type, 2001);
}
