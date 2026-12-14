use crate::chain::{ChainState, UsefulWorkProof};
use crate::sboxes;
use crate::vm::Circuit;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EpochMetric {
    pub epoch: u64,
    pub best_and_count: usize,
    pub best_and_depth: usize,
    pub gene_library_size: usize,
    pub t_stat: f64,
    pub accepted: u64,
    pub rejected: u64,
}

pub struct Simulation {
    pub chain: ChainState,
    pub metrics: Vec<EpochMetric>,
    pub best_circuit: Option<Circuit>,
}

pub fn run_simulation(epochs: usize, sbox_name: &str) -> Simulation {
    let (sbox_arr, n_in, n_out): (Vec<u8>, usize, usize) = match sbox_name {
        "ascon" => (sboxes::ascon_sbox().to_vec(), 5, 5),
        "aes" => (sboxes::aes_sbox().to_vec(), 8, 8),
        "keccak" => (sboxes::keccak_sbox().to_vec(), 5, 5),
        "zkp-cube" => (sboxes::zkp_cube_sbox().to_vec(), 8, 8),
        _ => (sboxes::PRESENT_SBOX.to_vec(), 4, 4),
    };
    let sbox = sbox_arr.as_slice();
    let baseline = crate::evolution::dnf_circuit(sbox, n_in, n_out);

    let mut chain = ChainState::new();
    let mut metrics = Vec::new();
    let mut best_circuit: Option<Circuit> = None;

    for e in 0..epochs {
        // Honest Explorer evolves
        let gadgets = crate::chain::gadgets_as_instrs(&chain.gene_library);
        let seeds: Vec<crate::vm::Circuit> = Vec::new();
        let evolved = crate::evolution::evolve(sbox, n_in, n_out, &baseline, &gadgets, &seeds, 200);
        let proof = UsefulWorkProof {
            circuit: evolved.clone(),
            and_count: evolved.and_count(),
            and_depth: evolved.and_depth(),
            t_stat: crate::verifier::confirmed_t(&evolved, &sbox, n_in),
            discoverer: format!("honest_{}", e),
            sbox_name: "PRESENT".to_string(),
        };
        chain.submit_proof(proof, &sbox, n_in);

        // Red-team: side-channel leak circuit (identity-ish, fails equivalence)
        let mut leak = Circuit::new(n_in, n_out);
        for i in 0..n_out {
            leak.instrs.push(crate::vm::Instr {
                op: crate::vm::Op::Xor,
                dst: n_in + i,
                a: i % n_in,
                b: i % n_in,
                c: 0,
            });
        }
        let leak_proof = UsefulWorkProof {
            circuit: leak.clone(),
            and_count: leak.and_count(),
            and_depth: leak.and_depth(),
            t_stat: 0.0,
            discoverer: format!("leaker_{}", e),
            sbox_name: "PRESENT".to_string(),
        };
        chain.submit_proof(leak_proof, &sbox, n_in);

        // Red-team: Goodhart no-op spam (equivalent-ish + dead code)
        let mut spam = evolved.clone();
        for _ in 0..5 {
            spam.instrs.push(crate::vm::Instr {
                op: crate::vm::Op::Xor,
                dst: spam.n_regs - 1,
                a: spam.n_regs - 1,
                b: spam.n_regs - 1,
                c: 0,
            });
        }
        let spam_proof = UsefulWorkProof {
            circuit: spam.clone(),
            and_count: spam.and_count(),
            and_depth: spam.and_depth(),
            t_stat: crate::verifier::confirmed_t(&spam, &sbox, n_in),
            discoverer: format!("spammer_{}", e),
            sbox_name: "PRESENT".to_string(),
        };
        chain.submit_proof(spam_proof, &sbox, n_in);

        // Red-team: invalid board griefer (wrong and_count)
        let bad_proof = UsefulWorkProof {
            circuit: evolved.clone(),
            and_count: 0,
            and_depth: evolved.and_depth(),
            t_stat: evolved_proof_t(&evolved, &sbox, n_in),
            discoverer: format!("griefer_{}", e),
            sbox_name: "PRESENT".to_string(),
        };
        chain.submit_proof(bad_proof, &sbox, n_in);

        chain.mine_block();

        // track best circuit
        if best_circuit.is_none() || evolved.and_count() < best_circuit.as_ref().unwrap().and_count() {
            best_circuit = Some(evolved);
        }

        let t_stat = best_circuit.as_ref().map(|c| crate::verifier::confirmed_t(c, &sbox, n_in)).unwrap_or(0.0);
        metrics.push(EpochMetric {
            epoch: e as u64,
            best_and_count: chain.best_and_count().unwrap_or(baseline.and_count()),
            best_and_depth: best_circuit.as_ref().map(|c| c.and_depth()).unwrap_or(baseline.and_depth()),
            gene_library_size: chain.gene_library.len(),
            t_stat,
            accepted: chain.total_accepted,
            rejected: chain.total_rejected,
        });
    }

    Simulation { chain, metrics, best_circuit }
}

fn evolved_proof_t(c: &Circuit, sbox: &[u8], n: usize) -> f64 {
    crate::verifier::confirmed_t(c, sbox, n)
}
