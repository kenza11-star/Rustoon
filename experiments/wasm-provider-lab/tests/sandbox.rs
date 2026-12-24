use rustoon_wasm_provider_lab::{Limits, Refusal, Title, catalog};

/// A guest whose memory holds `json` at offset 0 and whose `catalog` runs `body`.
fn guest(json: &str, body: &str) -> Vec<u8> {
    let data = json.replace('\\', "\\\\").replace('"', "\\\"");
    wat::parse_str(format!(
        r#"(module
             (memory (export "memory") 1)
             (data (i32.const 0) "{data}")
             (func (export "catalog") (result i32 i32) {body}))"#
    ))
    .unwrap()
}

fn returning(json: &str) -> Vec<u8> {
    let length = json.len();
    guest(json, &format!("i32.const 0 i32.const {length}"))
}

#[test]
fn a_well_behaved_guest_is_read() {
    let out = catalog(&returning(r#"[{"id":"a","title":"A"}]"#), Limits::default());
    assert_eq!(
        out,
        Ok(vec![Title {
            id: "a".into(),
            title: "A".into()
        }])
    );
}

#[test]
fn imports_are_refused() {
    let wasm = wat::parse_str(
        r#"(module
             (import "env" "read_file" (func))
             (memory (export "memory") 1)
             (func (export "catalog") (result i32 i32) i32.const 0 i32.const 0))"#,
    )
    .unwrap();
    assert!(matches!(
        catalog(&wasm, Limits::default()),
        Err(Refusal::Load(_))
    ));
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    let wasm = guest("", "(loop $again br $again) i32.const 0 i32.const 0");
    assert!(matches!(
        catalog(&wasm, Limits::default()),
        Err(Refusal::Run(_))
    ));
}

#[test]
fn memory_cannot_grow_past_the_limit() {
    // Traps if growing by 1000 pages (64 MiB) is refused, as it must be.
    let wasm = guest(
        "[]",
        "(if (i32.eq (memory.grow (i32.const 1000)) (i32.const -1)) (then unreachable))
         i32.const 0 i32.const 2",
    );
    assert!(matches!(
        catalog(&wasm, Limits::default()),
        Err(Refusal::Run(_))
    ));
}

#[test]
fn hostile_output_is_refused() {
    let outside = guest("", "i32.const -1 i32.const 16");
    let huge = guest("", "i32.const 0 i32.const 2000000000");
    for wasm in [
        outside,
        huge,
        returning("nonsense"),
        returning(r#"[{"id":"","title":"x"}]"#),
    ] {
        assert!(matches!(
            catalog(&wasm, Limits::default()),
            Err(Refusal::Output(_))
        ));
    }
}
