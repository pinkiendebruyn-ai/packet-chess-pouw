mod agents;
mod chain;
mod evolution;
mod sboxes;
mod sat_factor;
mod telemetry;
mod verifier;
mod vm;

use agents::run_simulation;
use std::env;
use telemetry::export;

fn main() {
    let mut epochs: usize = 50;
    let mut output = "telemetry_log.json".to_string();
    let mut sbox = "ascon".to_string();
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--epochs" => {
                epochs = args[i + 1].parse().unwrap_or(50);
                i += 2;
            }
            "--output" => {
                output = args[i + 1].clone();
                i += 2;
            }
            "--sbox" => {
                sbox = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }

    let sim = run_simulation(epochs, &sbox);
    for m in &sim.metrics {
        telemetry::print_progress(m.epoch as usize, epochs, m.best_and_count, m.gene_library_size);
    }
    match export(&output, epochs, &sbox, sim.metrics, &sim.chain, sim.best_circuit) {
        Ok(()) => println!("wrote {}", output),
        Err(e) => eprintln!("export error: {}", e),
    }
}
