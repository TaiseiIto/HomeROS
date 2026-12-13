use crate::command::run;

pub fn test() {
    for package in ["memory", "regex", "sync"] {
        run(&format!("cargo test --package {}", package));
    }
}
