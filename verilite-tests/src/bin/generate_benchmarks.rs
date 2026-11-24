use std::fs;
use std::path::PathBuf;

use verilite_tests::benchmark::{b1_project, b2_project};

fn write(name: &str, project: &verilite_core::Project) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("benches/data")
        .join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, project.to_json().unwrap()).unwrap();
}

fn main() {
    write("b1.json", &b1_project());
    write("b2.json", &b2_project());
}
