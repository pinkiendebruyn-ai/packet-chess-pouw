use crate::agents::EpochMetric;
use crate::chain::ChainState;
use crate::vm::Circuit;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneEntry {
    pub id: String,
    pub discoverer_id: String,
    pub and_cost: usize,
    pub reuse_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetryLog {
    pub epochs: usize,
    pub history: Vec<EpochMetric>,
    pub gene_library: Vec<GeneEntry>,
    pub best_and_count: Option<usize>,
    pub best_circuit: Option<Circuit>,
}

pub fn print_progress(epoch: usize, epochs: usize, best_and: usize, lib_size: usize) {
    println!("[epoch {}/{}] best_and={} gene_lib={}", epoch + 1, epochs, best_and, lib_size);
}

pub fn export(path: &str, epochs: usize, metrics: Vec<EpochMetric>, chain: &ChainState, best: Option<Circuit>) -> Result<(), String> {
    let gene_library: Vec<GeneEntry> = chain
        .gene_library
        .values()
        .map(|g| GeneEntry {
            id: g.id.clone(),
            discoverer_id: g.discoverer_id.clone(),
            and_cost: g.and_cost,
            reuse_count: g.reuse_count,
        })
        .collect();
    let log = TelemetryLog {
        epochs,
        history: metrics,
        gene_library,
        best_and_count: chain.best_and_count(),
        best_circuit: best,
    };
    let json = serde_json::to_string_pretty(&log).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}
