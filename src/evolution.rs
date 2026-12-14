use crate::verifier;
use crate::vm::{Circuit, Instr, Op};
use rand::Rng;
use std::collections::HashMap;

pub fn dnf_circuit(sbox: &[u8], n_in: usize, n_out: usize) -> Circuit {
    let mut c = Circuit::new(n_in, n_out);
    let mut reg = n_in;
    // ensure enough regs
    c.n_regs = n_in + n_out + (1 << n_in) * (n_in + 2) + 1024;
    // For each output bit
    for j in 0..n_out {
        // collect minterms
        let mut minterm_regs: Vec<usize> = Vec::new();
        for x in 0..(1usize << n_in) {
            if ((sbox[x] >> j) & 1) == 1 {
                // build minterm: AND of literals
                // literals: for each bit i, if (x>>i)&1 == 1 then input i else NOT input i
                let mut lit_regs: Vec<usize> = Vec::new();
                for i in 0..n_in {
                    if (x >> i) & 1 == 1 {
                        lit_regs.push(i);
                    } else {
                        // NOT input i -> new reg
                        let r = reg;
                        reg += 1;
                        c.instrs.push(Instr { op: Op::Not, dst: r, a: i, b: 0, c: 0 });
                        lit_regs.push(r);
                    }
                }
                // AND all
                if lit_regs.is_empty() {
                    minterm_regs.push(0);
                    continue;
                }
                let mut cur = lit_regs[0];
                for &lr in &lit_regs[1..] {
                    let r = reg; reg += 1;
                    c.instrs.push(Instr { op: Op::And, dst: r, a: cur, b: lr, c: 0 });
                    cur = r;
                }
                minterm_regs.push(cur);
            }
        }
        // OR all minterms into output register
        let out_reg = n_in + j;
        if minterm_regs.is_empty() {
            // output 0: set reg to 0 (already 0)
        } else {
            let mut cur = minterm_regs[0];
            for &mr in &minterm_regs[1..] {
                let r = reg; reg += 1;
                c.instrs.push(Instr { op: Op::Or, dst: r, a: cur, b: mr, c: 0 });
                cur = r;
            }
            // copy to out_reg via OR with 0? use reg already; set output by adding move: XOR out, cur, 0? need 0.
            // We'll just push a CMOV? Simpler: make out_reg alias by renaming impossible. Use XOR with itself? 
            // Instead set outputs vector to point to cur? outputs fixed. We'll record in a map not supported.
            // Push Or out_reg, cur, cur (idempotent) to copy value
            c.instrs.push(Instr { op: Op::Or, dst: out_reg, a: cur, b: cur, c: 0 });
        }
    }
    c.outputs = (0..n_out).map(|i| n_in + i).collect();
    c
}

fn get_mono(subset: usize, n_in: usize, c: &mut Circuit, reg: &mut usize, cache: &mut std::collections::HashMap<usize, usize>, const_one: usize) -> usize {
    if let Some(&r) = cache.get(&subset) {
        return r;
    }
    let bits: Vec<usize> = (0..n_in).filter(|&i| (subset >> i) & 1 == 1).collect();
    if bits.is_empty() {
        cache.insert(subset, const_one);
        return const_one;
    }
    if bits.len() == 1 {
        cache.insert(subset, bits[0]);
        return bits[0];
    }
    let rest_subset = subset ^ (1 << bits[0]);
    let r_rest = get_mono(rest_subset, n_in, c, reg, cache, const_one);
    let r = *reg;
    *reg += 1;
    c.instrs.push(Instr { op: Op::And, dst: r, a: bits[0], b: r_rest, c: 0 });
    cache.insert(subset, r);
    r
}

pub fn anf_circuit(sbox: &[u8], n_in: usize, n_out: usize) -> Circuit {
    let mut c = Circuit::new(n_in, n_out);
    c.n_regs = n_in + n_out + (1 << n_in) * 4 + 1024;
    let mut reg = n_in + n_out; // temps start after inputs+outputs
    // constant 1 register
    // ensure at least one temp
    let const_one = reg; reg += 1;
    // We'll set const_one = 1 by NOT of 0 in a zero reg. Need a zero reg: use output? Use a fresh zero reg.
    let zero_reg = reg; reg += 1;
    c.instrs.push(Instr { op: Op::Xor, dst: zero_reg, a: zero_reg, b: zero_reg, c: 0 }); // 0^0=0
    c.instrs.push(Instr { op: Op::Not, dst: const_one, a: zero_reg, b: 0, c: 0 }); // 1

    let mut cache: HashMap<usize, usize> = HashMap::new();

    for j in 0..n_out {
        // monomials for this output
        let mut monos: Vec<usize> = Vec::new();
        for s in 0..(1usize << n_in) {
            let mut coeff = 0u8;
            let mut sub = s;
            loop {
                coeff ^= (sbox[sub] >> j) & 1;
                if sub == 0 { break; }
                sub = (sub - 1) & s;
            }
            if coeff == 1 {
                monos.push(s);
            }
        }
        if monos.is_empty() {
            // output 0
            let out_reg = n_in + j;
            c.instrs.push(Instr { op: Op::Xor, dst: out_reg, a: zero_reg, b: zero_reg, c: 0 });
            continue;
        }
        let first = get_mono(monos[0], n_in, &mut c, &mut reg, &mut cache, const_one);
        let mut cur = first;
        for &s in &monos[1..] {
            let mr = get_mono(s, n_in, &mut c, &mut reg, &mut cache, const_one);
            let r = reg; reg += 1;
            c.instrs.push(Instr { op: Op::Xor, dst: r, a: cur, b: mr, c: 0 });
            cur = r;
        }
        let out_reg = n_in + j;
        c.instrs.push(Instr { op: Op::Xor, dst: out_reg, a: cur, b: zero_reg, c: 0 }); // copy
    }
    c.outputs = (0..n_out).map(|i| n_in + i).collect();
    c
}

pub fn fitness(c: &Circuit) -> i64 {
    (c.and_count() as i64) * 100 + (c.and_depth() as i64) * 10 + (c.xor_count() as i64)
}

pub fn mutate(c: &Circuit, gadgets: &[Vec<Instr>]) -> Circuit {
    let mut rng = rand::thread_rng();
    let mut out = c.clone();
    if out.instrs.is_empty() {
        return out;
    }
    let choice: u8 = rng.gen_range(0..6);
    match choice {
        0 => {
            // delete random instr
            let i = rng.gen_range(0..out.instrs.len());
            out.instrs.remove(i);
        }
        1 => {
            // swap two instrs
            if out.instrs.len() >= 2 {
                let i = rng.gen_range(0..out.instrs.len());
                let j = rng.gen_range(0..out.instrs.len());
                out.instrs.swap(i, j);
            }
        }
        2 => {
            // change op of random instr
            let i = rng.gen_range(0..out.instrs.len());
            let ops = [Op::Xor, Op::And, Op::Or, Op::Not];
            out.instrs[i].op = ops[rng.gen_range(0..ops.len())];
        }
        3 => {
            // change dst/src
            let i = rng.gen_range(0..out.instrs.len());
            let r = rng.gen_range(0..out.n_regs);
            if rng.gen_bool(0.5) {
                out.instrs[i].dst = r;
            } else {
                out.instrs[i].a = r;
            }
        }
        4 => {
            // splice gadget
            if !gadgets.is_empty() {
                let g = &gadgets[rng.gen_range(0..gadgets.len())];
                let pos = rng.gen_range(0..=out.instrs.len());
                for (k, ins) in g.iter().enumerate() {
                    out.instrs.insert(pos + k, ins.clone());
                }
            }
        }
        _ => {
            // insert identity xor 0? 
            let pos = rng.gen_range(0..=out.instrs.len());
            let r = rng.gen_range(0..out.n_regs);
            out.instrs.insert(pos, Instr { op: Op::Xor, dst: r, a: r, b: r, c: 0 });
        }
    }
    out
}

pub fn slp_compress(c: &Circuit) -> Circuit {
    // remove dead code
    let mut used = vec![false; c.n_regs];
    for &o in &c.outputs { if o < used.len() { used[o] = true; } }
    let mut keep = vec![false; c.instrs.len()];
    for i in (0..c.instrs.len()).rev() {
        let ins = &c.instrs[i];
        if used[ins.dst] {
            keep[i] = true;
            if ins.a < used.len() { used[ins.a] = true; }
            if ins.b < used.len() { used[ins.b] = true; }
            if ins.c < used.len() { used[ins.c] = true; }
        }
    }
    let mut out = c.clone();
    out.instrs = c.instrs.iter().enumerate().filter(|(i, _)| keep[*i]).map(|(_, x)| x.clone()).collect();
    out
}

pub fn evolve(
    sbox: &[u8],
    n_in: usize,
    n_out: usize,
    baseline: &Circuit,
    gadgets: &[Vec<Instr>],
    iterations: usize,
) -> Circuit {
    // start from min of baseline and anf
    let anf = anf_circuit(sbox, n_in, n_out);
    let mut best = if verifier::truth_table_check(baseline, sbox, n_in) && fitness(baseline) < fitness(&anf) {
        baseline.clone()
    } else if verifier::truth_table_check(&anf, sbox, n_in) {
        anf
    } else {
        baseline.clone()
    };
    // ensure best equivalent
    if !verifier::truth_table_check(&best, sbox, n_in) {
        best = baseline.clone();
    }
    let mut current = best.clone();
    let mut rng = rand::thread_rng();
    for _ in 0..iterations {
        let cand = mutate(&current, gadgets);
        if !verifier::truth_table_check(&cand, sbox, n_in) {
            continue;
        }
        // audit side-channel / noop
        let (ok, _) = verifier::audit(&cand, sbox, n_in);
        if !ok {
            continue;
        }
        if fitness(&cand) < fitness(&best) {
            best = cand.clone();
        }
        // simulated annealing acceptance
        if fitness(&cand) <= fitness(&current) {
            current = cand;
        } else if rng.gen_bool(0.05) {
            current = cand;
        }
    }
    let compressed = slp_compress(&best);
    if verifier::truth_table_check(&compressed, sbox, n_in) {
        let (ok, _) = verifier::audit(&compressed, sbox, n_in);
        if ok {
            return compressed;
        }
    }
    best
}
