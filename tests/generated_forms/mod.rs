//! Names whose documentation is inherited from the plain function.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(crate) fn names() -> BTreeSet<String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .flat_map(|source| {
            source
                .lines()
                .filter_map(|line| {
                    let rest = line.strip_prefix("pub fn ")?;
                    Some(rest.split(['(', '<']).next().unwrap().to_owned())
                })
                .collect::<Vec<_>>()
        })
        .collect()
}
