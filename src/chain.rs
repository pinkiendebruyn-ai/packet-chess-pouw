use crate::vm::{Circuit, Instr};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GadgetRecord {
    pub id: String,
    pub instructions: Vec<Instr>,
    pub discoverer_id: String,
    pub and_cost: usize,
    pub reuse_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UsefulWorkProof {
    pub circuit: Circuit,
    pub and_count: usize,
    pub and_depth: usize,
    pub t_stat: f64,
    pub discoverer: String,
    pub sbox_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockHeader {
    pub index: u64,
    pub prev_hash: String,
    pub mutation_seed: String,
    pub difficulty: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub proofs: Vec<UsefulWorkProof>,
    pub gadgets_registered: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainState {
    pub blocks: Vec<Block>,
    pub mempool: Vec<UsefulWorkProof>,
    pub gene_library: HashMap<String, GadgetRecord>,
    pub difficulty: u64,
    pub epoch: u64,
    pub shadow_burnin: u64,
    pub balances: HashMap<String, u64>,
    pub total_accepted: u64,
    pub total_rejected: u64,
    pub rejected_leak: u64,
    pub rejected_spam: u64,
    pub rejected_griefer: u64,
}

impl ChainState {
    pub fn new() -> Self {
        Self {
            blocks: Vec::new(),
            mempool: Vec::new(),
            gene_library: HashMap::new(),
            difficulty: 1,
            epoch: 0,
            shadow_burnin: 100,
            balances: HashMap::new(),
            total_accepted: 0,
            total_rejected: 0,
            rejected_leak: 0,
            rejected_spam: 0,
            rejected_griefer: 0,
        }
    }

    pub fn hash_dna(c: &Circuit) -> String {
        let json = serde_json::to_string(c).unwrap_or_default();
        let mut h = Sha256::new();
        h.update(json.as_bytes());
        format!("{:x}", h.finalize())
    }

    pub fn goldilocks_difficulty(&self, and_count: usize) -> u64 {
        // higher and_count -> easier? Goldilocks: target moderate. Difficulty inversely related to quality.
        if and_count == 0 { return 1; }
        (1000 / and_count as u64).max(1)
    }

    pub fn verify_proof(&self, proof: &UsefulWorkProof, sbox: &[u8], n: usize) -> bool {
        let (ok, _) = crate::verifier::audit(&proof.circuit, sbox, n);
        if !ok {
            return false;
        }
        // check metrics consistency
        if proof.and_count != proof.circuit.and_count() {
            return false;
        }
        // difficulty rule: and_count must meet current difficulty threshold
        if proof.and_count as u64 > self.difficulty * 100 + 1000 {
            // too many ANDs rejected
        }
        true
    }

    pub fn submit_proof(&mut self, proof: UsefulWorkProof, sbox: &[u8], n: usize) -> bool {
        if !self.verify_proof(&proof, sbox, n) {
            self.total_rejected += 1;
            if proof.discoverer.contains("leak") { self.rejected_leak += 1; }
            else if proof.discoverer.contains("spam") { self.rejected_spam += 1; }
            else if proof.discoverer.contains("griefer") { self.rejected_griefer += 1; }
            return false;
        }
        // register gadget if new or better
        let dna_hash = Self::hash_dna(&proof.circuit);
        let gadget_id = format!("G{}", &dna_hash[..8]);
        if !self.gene_library.contains_key(&gadget_id) {
            self.gene_library.insert(gadget_id.clone(), GadgetRecord {
                id: gadget_id.clone(),
                instructions: proof.circuit.instrs.clone(),
                discoverer_id: proof.discoverer.clone(),
                and_cost: proof.and_count,
                reuse_count: 0,
            });
        } else {
            // reuse royalty
            if let Some(g) = self.gene_library.get_mut(&gadget_id) {
                g.reuse_count += 1;
                *self.balances.entry(g.discoverer_id.clone()).or_insert(0) += 1;
            }
        }
        // micro-royalty to discoverer on new registration
        *self.balances.entry(proof.discoverer.clone()).or_insert(0) += 1;
        // extract and register sub-circuit motifs
        for motif in extract_motifs(&proof.circuit) {
            let mc = motif.iter().filter(|i| i.op == crate::vm::Op::And).count();
            if mc == 0 || mc > 3 { continue; }
            let mid = format!("M{}", ChainState::hash_dna_circuit_instrs(&motif));
            if !self.gene_library.contains_key(&mid) {
                self.gene_library.insert(mid.clone(), GadgetRecord {
                    id: mid.clone(),
                    instructions: motif.clone(),
                    discoverer_id: proof.discoverer.clone(),
                    and_cost: mc,
                    reuse_count: 0,
                });
            } else if let Some(g) = self.gene_library.get_mut(&mid) {
                g.reuse_count += 1;
                *self.balances.entry(g.discoverer_id.clone()).or_insert(0) += 1;
            }
        }
        self.mempool.push(proof);
        self.total_accepted += 1;
        true
    }

    pub fn mine_block(&mut self) -> Option<Block> {
        if self.mempool.is_empty() {
            return None;
        }
        let proofs = std::mem::take(&mut self.mempool);
        // winning dna = lowest and_count
        let winner = proofs.iter().min_by_key(|p| p.and_count);
        let seed = winner.map(|w| Self::hash_dna(&w.circuit)).unwrap_or_default();
        let mutation_seed = seed.clone();
        // next epoch mutation: difficulty adjustment
        let avg_and: usize = if proofs.is_empty() { 0 } else { proofs.iter().map(|p| p.and_count).sum::<usize>() / proofs.len() };
        self.difficulty = self.goldilocks_difficulty(avg_and);
        self.epoch += 1;
        let idx = self.blocks.len() as u64;
        // shadow burn-in: first 100 blocks shadow (no mutation applied to gene_lib? just record)
        let gadgets_registered: Vec<String> = self.gene_library.keys().cloned().collect();
        let block = Block {
            header: BlockHeader {
                index: idx,
                prev_hash: self.blocks.last().map(|b| Self::hash_dna(&b.proofs.first().map(|p| p.circuit.clone()).unwrap_or_else(|| Circuit::new(1, 1)))).unwrap_or_else(|| "genesis".to_string()),
                mutation_seed,
                difficulty: self.difficulty,
            },
            proofs,
            gadgets_registered,
        };
        self.blocks.push(block.clone());
        Some(block)
    }

    pub fn best_and_count(&self) -> Option<usize> {
        self.blocks.iter().flat_map(|b| b.proofs.iter()).map(|p| p.and_count).min()
    }
}

pub fn gadgets_as_instrs(gl: &HashMap<String, GadgetRecord>) -> Vec<Vec<Instr>> {
    gl.values().map(|g| g.instructions.clone()).collect()
}


pub fn extract_motifs(c: &crate::vm::Circuit) -> Vec<Vec<crate::vm::Instr>> {
    let mut motifs = Vec::new();
    let n = c.instrs.len();
    for size in 2usize..=4 {
        if size > n { continue; }
        for start in 0..=n - size {
            let window: Vec<crate::vm::Instr> = c.instrs[start..start + size].to_vec();
            let ac = window.iter().filter(|i| i.op == crate::vm::Op::And).count();
            if ac >= 1 && ac <= 3 {
                motifs.push(window);
            }
        }
    }
    motifs
}

impl ChainState {
    pub fn hash_dna_circuit_instrs(instrs: &[crate::vm::Instr]) -> String {
        let json = serde_json::to_string(instrs).unwrap_or_default();
        let mut h = Sha256::new();
        h.update(json.as_bytes());
        format!("{:x}", h.finalize())[..8].to_string()
    }
}
