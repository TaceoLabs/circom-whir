//! Circom witness extension: compute the full witness from circuit inputs with
//! [circom-witness-rs](https://github.com/philsippl/circom-witness-rs).
//!
//! The circuit is given as a witness graph built once with `circom-witness-graph-builder`.
//! It must be built with the same Circom optimization level as the R1CS. BN254 only.

use ark_bn254::Fr;
pub use circom_witness_rs::Graph;
use eyre::{Context, Result, bail, ensure, eyre};
use ruint::aliases::U256;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// Circuit inputs: signal name to its (flattened) values.
pub type Inputs = HashMap<String, Vec<U256>>;

/// Load a witness graph file.
pub fn load_graph(path: impl AsRef<Path>) -> Result<Graph> {
    let bytes = std::fs::read(path.as_ref())
        .with_context(|| format!("open witness graph {}", path.as_ref().display()))?;
    circom_witness_rs::init_graph(&bytes).context("parse witness graph")
}

/// Parse a Circom input JSON object. Values are decimal strings or numbers, in arbitrarily
/// nested arrays, which are flattened in order.
pub fn parse_inputs(json: &str) -> Result<Inputs> {
    fn flatten(value: &Value, out: &mut Vec<U256>) -> Result<()> {
        match value {
            Value::Array(values) => values.iter().try_for_each(|v| flatten(v, out))?,
            Value::String(s) => out.push(s.parse().map_err(|e| eyre!("invalid value {s}: {e}"))?),
            Value::Number(n) if n.is_u64() => out.push(U256::from(n.as_u64().unwrap())),
            other => bail!("unsupported input value {other}"),
        }
        Ok(())
    }

    let object: HashMap<String, Value> =
        serde_json::from_str(json).context("parse Circom inputs")?;
    object
        .into_iter()
        .map(|(name, value)| {
            let mut values = Vec::new();
            flatten(&value, &mut values).with_context(|| format!("input signal {name}"))?;
            Ok((name, values))
        })
        .collect()
}

/// Compute the full witness (index 0 is the constant one) for the given inputs.
pub fn generate_witness(graph: &Graph, inputs: &Inputs) -> Result<Vec<Fr>> {
    let mut buffer =
        circom_witness_rs::get_inputs_buffer(circom_witness_rs::get_inputs_size(graph));
    let names: Vec<_> = inputs.keys().cloned().collect();
    let mapping = circom_witness_rs::try_get_input_mapping(&names, graph)?;

    let expected: u64 = graph.input_mapping.iter().map(|i| i.signalsize).sum();
    let num_values: usize = inputs.values().map(Vec::len).sum();
    ensure!(
        num_values as u64 == expected,
        "circuit expects {expected} input values, got {num_values}"
    );
    for (name, values) in inputs {
        let slot = buffer
            .get_mut(mapping[name]..)
            .and_then(|s| s.get_mut(..values.len()))
            .ok_or_else(|| eyre!("too many values for input signal {name}"))?;
        slot.copy_from_slice(values);
    }

    graph
        .evaluate(&buffer, None)?
        .into_iter()
        .map(|w| Fr::try_from(w).map_err(|e| eyre!("witness value not in field: {e:?}")))
        .collect()
}

/// Load a witness graph and a Circom input JSON file and compute the full witness.
pub fn generate_witness_from_files(
    graph_path: impl AsRef<Path>,
    inputs_path: impl AsRef<Path>,
) -> Result<Vec<Fr>> {
    let graph = load_graph(graph_path)?;
    let json = std::fs::read_to_string(inputs_path.as_ref())
        .with_context(|| format!("open inputs file {}", inputs_path.as_ref().display()))?;
    generate_witness(&graph, &parse_inputs(&json)?)
}
