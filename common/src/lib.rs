use std::{fs, path::Path};

pub fn input(year: u16, day: u8) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../inputs")
        .join(year.to_string())
        .join(format!("day{day:02}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
        .trim()
        .to_owned()
}
