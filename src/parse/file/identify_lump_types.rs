use crate::parse::models::{DirectoryEntry, LumpType};
use regex::Regex;
use std::io;
use std::sync::LazyLock;

static MAP_MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^MAP[0-9]{2}|E[1-9]M[0-9]$").unwrap());

pub fn identify_lump_types(directory: &mut [DirectoryEntry]) -> io::Result<()> {
    let mut current_lump_type = LumpType::Other;
    let mut next_expected_lump_names: Vec<&str> = Vec::new();

    for entry in directory {
        // entry.lump_type = Some(current_lump_type); entry.name.as_str()
        if current_lump_type == LumpType::Map {
            if next_expected_lump_names.contains(&entry.name.as_str()) {
                entry.lump_type = Some(LumpType::Map);
                next_expected_lump_names = match entry.name.as_str() {
                    "THINGS" => vec!["LINEDEFS"],
                    "LINEDEFS" => vec!["SIDEDEFS"],
                    "SIDEDEFS" => vec!["VERTEXES"],
                    "VERTEXES" => vec!["SECTORS", "SEGS"],
                    "SEGS" => vec!["SSECTORS"],
                    "SSECTORS" => vec!["NODES"],
                    "NODES" => vec!["SECTORS"],
                    "SECTORS" => vec!["REJECT"],
                    "REJECT" => vec!["BLOCKMAP"],
                    _ => Vec::new(), //i.e. BLOCKMAP
                };
                if next_expected_lump_names.is_empty() {
                    current_lump_type = LumpType::Other;
                    continue;
                }
            } else if next_expected_lump_names.contains(&"REJECT")
                || next_expected_lump_names.contains(&"BLOCKMAP")
            {
                // entry doesn't match; if we were expecting
                // REJECT or BLOCKMAP that's fine. it hasn't been built yet
                // This path will fall through to to code below to determine lump type
                current_lump_type = LumpType::Other;
            } else {
                //OH DEAR! the expected map entry wasn't there. We need to report/handle this
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "Expected map entry {} not found",
                        next_expected_lump_names.join(", ")
                    ),
                ));
            }
        }

        //look for expected closing marker lumps
        if next_expected_lump_names.contains(&entry.name.as_str()) {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Other;
            next_expected_lump_names = Vec::new();
            continue;
        } else if entry.name == "F_START" {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Flat;
            next_expected_lump_names = vec!["F_END"];
            continue;
        } else if entry.name == "FF_START" {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Flat;
            next_expected_lump_names = vec!["FF_END"];
            continue;
        } else if entry.name == "P_START" {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Patch;
            next_expected_lump_names = vec!["P_END"];
            continue;
        } else if entry.name == "PP_START" {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Patch;
            next_expected_lump_names = vec!["PP_END"];
            continue;
        } else if MAP_MARKER.is_match(&entry.name) {
            entry.lump_type = Some(LumpType::Marker);
            current_lump_type = LumpType::Map;
            next_expected_lump_names = vec!["THINGS"];
            continue;
        }
        entry.lump_type = Some(current_lump_type);
    }
    Ok(())
}
