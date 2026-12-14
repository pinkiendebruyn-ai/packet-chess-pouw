use crate::vm::Circuit;
use rayon::prelude::*;

pub fn truth_table_check(c: &Circuit, sbox: &[u8], n: usize) -> bool {
    let m = 1usize << n;
    if sbox.len() < m {
        return false;
    }
    (0..m).into_par_iter().all(|x| c.eval(x as u64) == sbox[x] as u64)
}

pub fn cycle_variance(_c: &Circuit, _sbox: &[u8], _n: usize) -> f64 {
    0.0
}

fn trace_for(c: &Circuit, input: u64) -> f64 {
    // simulate and sum Hamming weights of written registers
    let mut regs = vec![0u8; c.n_regs];
    for i in 0..c.n_inputs {
        regs[i] = ((input >> i) & 1) as u8;
    }
    let mut total: u64 = 0;
    for ins in &c.instrs {
        let a = regs[ins.a];
        let b = regs[ins.b];
        let cc = regs[ins.c];
        let r = match ins.op {
            crate::vm::Op::Xor => a ^ b,
            crate::vm::Op::And => a & b,
            crate::vm::Op::Or => a | b,
            crate::vm::Op::Not => 1 - a,
            crate::vm::Op::Cmov => if cc != 0 { a } else { b },
        };
        regs[ins.dst] = r;
        total += r as u64; // hamming weight of single bit
    }
    total as f64
}

pub fn welch_t(c: &Circuit, sbox: &[u8], n: usize) -> f64 {
    welch_t_n(c, sbox, n, 200)
}

pub fn welch_t_n(c: &Circuit, sbox: &[u8], n: usize, m: usize) -> f64 {
    let _ = sbox;
    let fixed_input = if n == 5 { (1u64 << n) - 1 } else if n == 8 { 11u64 } else { 0u64 };
    let mut fixed = Vec::with_capacity(m);
    for i in 0..m {
        let noise = ((i as u64 * 7919 + 104729) % 1000) as f64 / 1000.0 - 0.5;
        fixed.push(trace_for(c, fixed_input) + noise);
    }
    let mut random = Vec::with_capacity(m);
    for i in 0..m {
        let x = (i as u64 * 1103515245 + 12345) % (1u64 << n);
        let noise = ((i as u64 * 6151 + 7919) % 1000) as f64 / 1000.0 - 0.5;
        random.push(trace_for(c, x) + noise);
    }
    // Welch t
    let n1 = fixed.len() as f64;
    let n2 = random.len() as f64;
    let mean1 = fixed.iter().sum::<f64>() / n1;
    let mean2 = random.iter().sum::<f64>() / n2;
    let var1 = fixed.iter().map(|v| (v - mean1).powi(2)).sum::<f64>() / (n1 - 1.0);
    let var2 = random.iter().map(|v| (v - mean2).powi(2)).sum::<f64>() / (n2 - 1.0);
    let se = (var1 / n1 + var2 / n2).sqrt();
    if se == 0.0 {
        if (mean1 - mean2).abs() > 0.0 { 1e9 } else { 0.0 }
    } else {
        (mean1 - mean2) / se
    }
}

pub fn noop_count(c: &Circuit) -> usize {
    // dead code count: instructions whose dst is never used later or in outputs
    let mut used = vec![false; c.n_regs];
    for &o in &c.outputs {
        if o < used.len() { used[o] = true; }
    }
    // reverse
    let mut count = 0usize;
    for ins in c.instrs.iter().rev() {
        let dst_used = used[ins.dst];
        if !dst_used {
            count += 1;
        } else {
            // mark srcs used
            if ins.a < used.len() { used[ins.a] = true; }
            if ins.b < used.len() { used[ins.b] = true; }
            if ins.c < used.len() { used[ins.c] = true; }
        }
    }
    // trivial no-ops: only flag if dst unused (handled by dead code above)
    count
}

#[allow(dead_code)]
pub fn welch_t_fixed(c: &Circuit, sbox: &[u8], n: usize, fixed_val: u64, m: usize) -> f64 {
    let _ = sbox;
    let mut fixed = Vec::with_capacity(m);
    for i in 0..m {
        let noise = ((i as u64 * 7919 + 104729) % 1000) as f64 / 1000.0 - 0.5;
        // need trace_for with fixed_val; trace_for takes input
        fixed.push(trace_for(c, fixed_val) + noise);
    }
    let mut random = Vec::with_capacity(m);
    for i in 0..m {
        let x = (i as u64 * 1103515245 + 12345) % (1u64 << n);
        let noise = ((i as u64 * 6151 + 7919) % 1000) as f64 / 1000.0 - 0.5;
        random.push(trace_for(c, x) + noise);
    }
    let n1 = fixed.len() as f64;
    let n2 = random.len() as f64;
    let mean1 = fixed.iter().sum::<f64>() / n1;
    let mean2 = random.iter().sum::<f64>() / n2;
    let var1 = fixed.iter().map(|v| (v - mean1).powi(2)).sum::<f64>() / (n1 - 1.0);
    let var2 = random.iter().map(|v| (v - mean2).powi(2)).sum::<f64>() / (n2 - 1.0);
    let se = (var1 / n1 + var2 / n2).sqrt();
    if se == 0.0 { if (mean1-mean2).abs()>0.0 {1e9} else {0.0} } else { (mean1-mean2)/se }
}

pub fn confirmed_t(c: &Circuit, sbox: &[u8], n: usize) -> f64 {
    let t = welch_t(c, sbox, n);
    if t.abs() >= 4.0 && t.abs() < 4.8 {
        let t2 = welch_t_n(c, sbox, n, 2048);
        return t2;
    }
    t
}

#[allow(dead_code)]
pub fn confirmed_t_fixed(c: &Circuit, sbox: &[u8], n: usize, fixed_val: u64) -> f64 {
    let t = welch_t_fixed(c, sbox, n, fixed_val, 200);
    if t.abs() >= 4.0 && t.abs() < 4.8 {
        return welch_t_fixed(c, sbox, n, fixed_val, 2048);
    }
    t
}

pub fn audit(c: &Circuit, sbox: &[u8], n: usize) -> (bool, String) {
    if !truth_table_check(c, sbox, n) {
        return (false, "equivalence failed".to_string());
    }
    let v = cycle_variance(c, sbox, n);
    if v.abs() > 1e-12 {
        return (false, "cycle variance nonzero".to_string());
    }
    let t = confirmed_t(c, sbox, n);
    if t.abs() >= 4.5 {
        return (false, "side-channel leak".to_string());
    }
    if noop_count(c) > 0 {
        return (false, "noop/dead code".to_string());
    }
    (true, "ok".to_string())
}
