use rstest::{fixture, rstest};

use super::super::super::parsers::parse_pnames;
use crate::resource::buffer::WadBuffer;

#[fixture]
fn pnames_lump() -> WadBuffer {
    let data = include_bytes!("../../../../../test/data/PNAMES.lmp").to_vec();
    WadBuffer::new(data)
}

#[rstest]
fn test_parse_pnames(pnames_lump: WadBuffer) {
    let pnames = parse_pnames(&pnames_lump);
    assert_eq!(pnames.len(), 2);
    assert_eq!(pnames[0].name_p, "DFPLN05");
    assert_eq!(pnames[1].name_p, "OTECHB01");
}
