use crate::agents::EpochMetric;
use crate::chain::ChainState;
use crate::vm::Circuit;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GeneEntry {
    pub id: String,
    pub discoverer_id: String,
    pub and_cost: usize,
    pub reuse_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetryLog {
    pub sbox: String,
    pub epochs: usize,
    pub history: Vec<EpochMetric>,
    pub gene_library: Vec<GeneEntry>,
    pub best_and_count: Option<usize>,
    pub best_circuit: Option<Circuit>,
}

pub fn print_progress(epoch: usize, epochs: usize, best_and: usize, lib_size: usize) {
    println!("[epoch {}/{}] best_and={} gene_lib={}", epoch + 1, epochs, best_and, lib_size);
}

pub fn export(path: &str, epochs: usize, sbox_name: &str, metrics: Vec<EpochMetric>, chain: &ChainState, best: Option<Circuit>) -> Result<(), String> {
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
        sbox: sbox_name.to_string(),
        epochs,
        history: metrics.clone(),
        gene_library,
        best_and_count: chain.best_and_count(),
        best_circuit: best.clone(),
    };
    let json = serde_json::to_string_pretty(&log).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;

    // Write BENCHMARK_REPORT.md
    let _ = fs::create_dir_all("docs");
    let report_path = if Path::new("docs").exists() { "docs/BENCHMARK_REPORT.md" } else { "BENCHMARK_REPORT.md" };
    let (gn, gi, go_vec) = match sbox_name {
        "ascon" => (5usize, 5usize, crate::sboxes::ascon_sbox().to_vec()),
        "aes" => (8usize, 8usize, crate::sboxes::aes_sbox().to_vec()),
        _ => (4usize, 4usize, crate::sboxes::PRESENT_SBOX.to_vec()),
    };
    let _ = gn;
    let genesis_and = crate::evolution::dnf_circuit(&go_vec, gi, gi).and_count();
    // milestone: epochs where best_and_count or depth improved
    let mut milestones = Vec::new();
    let mut best_ac = usize::MAX;
    let mut best_ad = usize::MAX;
    for m in &metrics {
        if m.best_and_count < best_ac || m.best_and_depth < best_ad {
            best_ac = best_ac.min(m.best_and_count);
            best_ad = best_ad.min(m.best_and_depth);
            milestones.push(m.clone());
        }
    }
    // max t
    let max_t = metrics.iter().map(|m| m.t_stat.abs()).fold(0.0f64, f64::max);
    // top gadgets
    let mut gadgets: Vec<_> = chain.gene_library.values().cloned().collect();
    gadgets.sort_by(|a,b| b.reuse_count.cmp(&a.reuse_count));
    let mut report = String::new();
    report.push_str(&format!("# Benchmark Report: Packet Chess PoUW ({})\n\n", sbox_name.to_uppercase()));
    report.push_str("## Executive Summary\n\n");
    report.push_str("| Metric | Value |\n|---|---|\n");
    report.push_str(&format!("| Genesis AND count | {} |\n", genesis_and));
    report.push_str(&format!("| Final AND count | {} |\n", chain.best_and_count().unwrap_or(0)));
    let reduction = if genesis_and > 0 { (genesis_and as f64 - chain.best_and_count().unwrap_or(0) as f64) / genesis_and as f64 * 100.0 } else { 0.0 };
    report.push_str(&format!("| Multiplicative Complexity Reduction | {:.1}% |\n", reduction));
    let final_depth = metrics.last().map(|m| m.best_and_depth).unwrap_or(0);
    report.push_str(&format!("| Final AND depth | {} |\n", final_depth));
    report.push_str(&format!("| Accepted blocks | {} |\n", chain.total_accepted));
    report.push_str(&format!("| Rejected blocks | {} |\n", chain.total_rejected));
    report.push_str(&format!("| Max Welch |t| | {:.3} |\n\n", max_t));
    report.push_str("## Epoch Milestones\n\n");
    report.push_str("| Epoch | AND count | AND depth | gene_lib |\n|---|---|---|---|\n");
    for m in &milestones {
        report.push_str(&format!("| {} | {} | {} | {} |\n", m.epoch, m.best_and_count, m.best_and_depth, m.gene_library_size));
    }
    report.push_str("\n## Top Gadgets Leaderboard\n\n");
    report.push_str("| id | and_cost | reuse_count | discoverer |\n|---|---|---|---|\n");
    for g in gadgets.iter().take(10) {
        report.push_str(&format!("| {} | {} | {} | {} |\n", g.id, g.and_cost, g.reuse_count, g.discoverer_id));
    }
    report.push_str("\n## Adversarial Audit\n\n");
    report.push_str(&format!("- Side-Channel Leakers blocked: {}\n", chain.rejected_leak));
    report.push_str(&format!("- Goodhart No-Op Spammers blocked: {}\n", chain.rejected_spam));
    report.push_str(&format!("- Invalid-Board Griefers blocked: {}\n", chain.rejected_griefer));
    report.push_str("\n## Primitive Targets\n\n");
    report.push_str("| Primitive | Target ANDs |\n|---|---|\n");
    report.push_str("| PRESENT-4 | 4 |\n");
    report.push_str("| ASCON-5 | 5 |\n");
    report.push_str("| KECCAK-CHI-5 | 5 (depth 1) |\n");
    report.push_str("| ZKP-CUBE-8 | 11-16 |\n");
    report.push_str("| AES-8 | 32 |\n\n");
    report.push_str("\n## Verified Optimal Circuit\n\n");
    if let Some(c) = &best {
        report.push_str("```\n");
        for (i, ins) in c.instrs.iter().enumerate() {
            report.push_str(&format!("{:3}: {:?} dst={} a={} b={}\n", i, ins.op, ins.dst, ins.a, ins.b));
        }
        report.push_str("```\n");
    }
    let _ = fs::write(report_path, report);
    Ok(())
}
