//! Experiment: can a provider run as untrusted WebAssembly? Not used by any app.
//!
//! The guest gets no imports at all, so it cannot reach files, the network or
//! the clock. It exports its `memory` and `catalog() -> (pointer, length)`,
//! which names a JSON list in that memory. The host bounds CPU, memory and
//! output size, and checks the data as it would any provider's.

use serde::Deserialize;
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub fuel: u64,
    pub memory_bytes: usize,
    pub output_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            fuel: 10_000_000,
            memory_bytes: 16 * 1024 * 1024,
            output_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Title {
    pub id: String,
    pub title: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not a module we accept, including one that asks for imports.
    Load(String),
    /// Ran out of fuel or memory, or trapped.
    Run(String),
    Output(&'static str),
}

pub fn catalog(wasm: &[u8], limits: Limits) -> Result<Vec<Title>, Refusal> {
    let load = |e: wasmi::Error| Refusal::Load(e.to_string());
    let run = |e: wasmi::Error| Refusal::Run(e.to_string());

    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, wasm).map_err(load)?;
    let bounds = StoreLimitsBuilder::new()
        .memory_size(limits.memory_bytes)
        .instances(1)
        .memories(1)
        .tables(1)
        .table_elements(10_000)
        .build();
    let mut store: Store<StoreLimits> = Store::new(&engine, bounds);
    store.limiter(|bounds| bounds);
    store.set_fuel(limits.fuel).map_err(load)?;

    // An empty linker: any import makes this fail.
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .map_err(load)?;
    let memory = instance
        .get_memory(&store, "memory")
        .ok_or_else(|| Refusal::Load("no exported memory".into()))?;
    let entry = instance
        .get_typed_func::<(), (u32, u32)>(&store, "catalog")
        .map_err(load)?;
    let (pointer, length) = entry.call(&mut store, ()).map_err(run)?;

    let (pointer, length) = (pointer as usize, length as usize);
    if length > limits.output_bytes {
        return Err(Refusal::Output("too large"));
    }
    let bytes = pointer
        .checked_add(length)
        .and_then(|end| memory.data(&store).get(pointer..end))
        .ok_or(Refusal::Output("outside the guest's memory"))?;
    let titles: Vec<Title> =
        serde_json::from_slice(bytes).map_err(|_| Refusal::Output("not the expected JSON"))?;
    let acceptable = |s: &str| !s.is_empty() && s.len() <= 512 && !s.chars().any(char::is_control);
    if !titles
        .iter()
        .all(|t| acceptable(&t.id) && acceptable(&t.title))
    {
        return Err(Refusal::Output("malformed id or title"));
    }
    Ok(titles)
}
