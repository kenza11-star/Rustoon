//! The reader must not know which providers exist, and providers must not
//! reach the database or the app around them.

use std::path::Path;

fn workspace_dependencies(crate_dir: &str) -> Vec<String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_dir)
        .join("Cargo.toml");
    std::fs::read_to_string(manifest)
        .unwrap()
        .lines()
        .skip_while(|line| *line != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.strip_prefix("rustoon-"))
        .map(|line| line.split(['.', ' ', '=']).next().unwrap().to_owned())
        .collect()
}

#[test]
fn the_reader_depends_only_on_the_domain() {
    assert_eq!(workspace_dependencies("reader"), ["domain"]);
}

#[test]
fn providers_get_no_storage_or_application_access() {
    for provider in ["demo", "peppercarrot", "commons"] {
        for dependency in workspace_dependencies(&format!("providers/{provider}")) {
            assert!(
                ["domain", "network", "provider-api"].contains(&dependency.as_str()),
                "{provider} depends on rustoon-{dependency}"
            );
        }
    }
}
