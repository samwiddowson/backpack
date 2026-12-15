use rstest::rstest;

use super::super::identify_lump_types::identify_lump_types;
use super::super::super::lumps::{DirectoryEntry, LumpType};
use std::io;

fn identify(names: &[&str]) -> io::Result<Vec<LumpType>> {
    let mut directory: Vec<DirectoryEntry> = names
        .iter()
        .map(|name| DirectoryEntry {
            filepos: 0,
            size: 0,
            name: (*name).to_string(),
            lump_type: None,
        })
        .collect();
    identify_lump_types(&mut directory)?;
    Ok(directory
        .into_iter()
        .map(|entry| entry.lump_type.expect("lump type is set"))
        .collect())
}

#[rstest]
#[case::unmarked(
    &["PLAYPAL", "COLORMAP", "PNAMES"],
    &[LumpType::Other, LumpType::Other, LumpType::Other]
)]
#[case::flats_and_patches(
    &[
        "F_START", "FLOOR", "F_END",
        "FF_START", "FLOOR2", "FF_END",
        "P_START", "WALL", "P_END",
        "PP_START", "WALL2", "PP_END",
        "PLAYPAL",
    ],
    &[
        LumpType::Marker, LumpType::Flat, LumpType::Marker,
        LumpType::Marker, LumpType::Flat, LumpType::Marker,
        LumpType::Marker, LumpType::Patch, LumpType::Marker,
        LumpType::Marker, LumpType::Patch, LumpType::Marker,
        LumpType::Other,
    ]
)]
#[case::map_with_nodes(
    &[
        "MAP01", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES",
        "SEGS", "SSECTORS", "NODES", "SECTORS", "REJECT", "BLOCKMAP",
        "PLAYPAL",
    ],
    &[
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map,
        LumpType::Other,
    ]
)]
#[case::episode_map(
    &[
        "E1M1", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES",
        "SEGS", "SSECTORS", "NODES", "SECTORS", "REJECT", "BLOCKMAP",
        "PLAYPAL",
    ],
    &[
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map,
        LumpType::Other,
    ]
)]
#[case::map_without_nodes(
    &[
        "MAP01", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES",
        "SECTORS", "REJECT", "BLOCKMAP",
    ],
    &[
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map, LumpType::Map,
    ]
)]
#[case::map_without_reject(
    &[
        "MAP01", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES", "SECTORS",
        "PNAMES",
    ],
    &[
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Other,
    ]
)]
#[case::map_without_blockmap(
    &[
        "MAP01", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES", "SECTORS", "REJECT",
        "PLAYPAL",
    ],
    &[
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Other,
    ]
)]
#[case::sections_in_sequence(
    &[
        "PLAYPAL",
        "F_START", "FLOOR", "F_END",
        "MAP01", "THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES",
        "SECTORS", "REJECT", "BLOCKMAP",
        "P_START", "WALL", "P_END",
    ],
    &[
        LumpType::Other,
        LumpType::Marker, LumpType::Flat, LumpType::Marker,
        LumpType::Marker,
        LumpType::Map, LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Map, LumpType::Map, LumpType::Map,
        LumpType::Marker, LumpType::Patch, LumpType::Marker,
    ]
)]
fn test_identify_lump_types(#[case] names: &[&str], #[case] expected: &[LumpType]) {
    let types = identify(names).unwrap();
    assert_eq!(types, expected);
}

#[rstest]
fn test_missing_required_map_lump_is_an_error() {
    let error = identify(&["MAP01", "THINGS", "SIDEDEFS"]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("LINEDEFS"));
}
