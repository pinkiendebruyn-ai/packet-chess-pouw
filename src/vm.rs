use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Xor,
    And,
    Or,
    Not,
    Cmov,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instr {
    pub op: Op,
    pub dst: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Circuit {
    pub n_inputs: usize,
    pub n_outputs: usize,
    pub n_regs: usize,
    pub instrs: Vec<Instr>,
    pub outputs: Vec<usize>,
}

#[allow(dead_code)]
impl Circuit {
    pub fn new(n_inputs: usize, n_outputs: usize) -> Self {
        let n_regs = n_inputs + n_outputs + 16;
        Self {
            n_inputs,
            n_outputs,
            n_regs,
            instrs: Vec::new(),
            outputs: (0..n_outputs).map(|i| n_inputs + i).collect(),
        }
    }

    pub fn and_count(&self) -> usize {
        self.instrs.iter().filter(|i| i.op == Op::And).count()
    }

    pub fn xor_count(&self) -> usize {
        self.instrs.iter().filter(|i| i.op == Op::Xor).count()
    }

    pub fn cycle_cost(&self) -> u64 {
        self.instrs.iter().map(|i| match i.op {
            Op::Xor | Op::Not => 1u64,
            Op::And | Op::Or => 10u64,
            Op::Cmov => 1u64,
        }).sum()
    }

    pub fn and_depth(&self) -> usize {
        // multiplicative depth
        let mut depth = vec![0usize; self.n_regs];
        for ins in &self.instrs {
            let da = depth[ins.a];
            let db = depth[ins.b];
            let dc = depth[ins.c];
            let d = match ins.op {
                Op::And => da.max(db) + 1,
                _ => da.max(db).max(dc),
            };
            if d > depth[ins.dst] {
                depth[ins.dst] = d;
            }
        }
        self.outputs.iter().map(|&o| depth[o]).max().unwrap_or(0)
    }

    pub fn eval(&self, input: u64) -> u64 {
        let mut regs = vec![0u8; self.n_regs];
        for i in 0..self.n_inputs {
            regs[i] = ((input >> i) & 1) as u8;
        }
        for ins in &self.instrs {
            let a = regs[ins.a];
            let b = regs[ins.b];
            let c = regs[ins.c];
            let r = match ins.op {
                Op::Xor => a ^ b,
                Op::And => a & b,
                Op::Or => a | b,
                Op::Not => 1 - a,
                Op::Cmov => if c != 0 { a } else { b },
            };
            regs[ins.dst] = r;
        }
        let mut out = 0u64;
        for (j, &r) in self.outputs.iter().enumerate() {
            if regs[r] != 0 {
                out |= 1u64 << j;
            }
        }
        out
    }

    pub fn eval_bitsliced(&self, inputs: &[u64]) -> Vec<u64> {
        // inputs: n_inputs planes; returns output planes
        let mut regs = vec![0u64; self.n_regs];
        for i in 0..self.n_inputs {
            regs[i] = inputs[i];
        }
        for ins in &self.instrs {
            let a = regs[ins.a];
            let b = regs[ins.b];
            let c = regs[ins.c];
            let r = match ins.op {
                Op::Xor => a ^ b,
                Op::And => a & b,
                Op::Or => a | b,
                Op::Not => !a,
                Op::Cmov => {
                    // bitwise select
                    let m = if c == u64::MAX { u64::MAX } else { c }; // approximate
                    (a & m) | (b & !m)
                }
            };
            regs[ins.dst] = r;
        }
        self.outputs.iter().map(|&o| regs[o]).collect()
    }
}

// Epoch-mutated register grid dead zones: apply by flipping some high registers to 0 after each epoch.
#[allow(dead_code)]
pub fn apply_dead_zones(c: &mut Circuit, epoch: u64) {
    // no-op on circuit; dead zones are a runtime concept. We record in telemetry separately.
    let _ = (c, epoch);
}
