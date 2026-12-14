use crate::verifier;
use crate::vm::{Circuit, Instr, Op};
use rand::Rng;
use std::collections::HashMap;

pub fn dnf_circuit(sbox: &[u8], n_in: usize, n_out: usize) -> Circuit {
    let mut c = Circuit::new(n_in, n_out);
    let mut reg = n_in;
    // ensure enough regs
    c.n_regs = n_in + n_out + (1 << n_in) * (n_in + 2) + 100000;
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

pub fn present_optimized() -> Circuit {
    let n_in = 4usize;
    let n_out = 4usize;
    let mut c = Circuit::new(n_in, n_out);
    c.n_regs = 32;
    // Input bit reversal: X0=bit3, X1=bit2, X2=bit1, X3=bit0
    let x0 = 3usize;
    let x1 = 2usize;
    let x2 = 1usize;
    let x3 = 0usize;
    let mut ins = Vec::new();
    // temps
    let t1 = 8usize;
    let t2 = 9usize;
    let t3 = 10usize;
    let y3 = 11usize;
    let t4 = 12usize;
    let y2 = 13usize;
    let y0 = 14usize;
    let y1 = 15usize;
    ins.push(Instr { op: Op::Xor, dst: t1, a: x2, b: x1, c: 0 }); // T1=X2^X1
    ins.push(Instr { op: Op::And, dst: t2, a: x1, b: t1, c: 0 }); // T2=X1&T1
    ins.push(Instr { op: Op::Xor, dst: t3, a: x0, b: t2, c: 0 }); // T3=X0^T2
    ins.push(Instr { op: Op::Xor, dst: y3, a: x3, b: t3, c: 0 }); // Y3=X3^T3
    ins.push(Instr { op: Op::And, dst: t2, a: t1, b: t3, c: 0 }); // T2=T1&T3
    ins.push(Instr { op: Op::Xor, dst: t1, a: t1, b: y3, c: 0 }); // T1^=Y3
    ins.push(Instr { op: Op::Xor, dst: t2, a: t2, b: x1, c: 0 }); // T2^=X1
    // T4 = X3 | T2 via De Morgan
    ins.push(Instr { op: Op::Not, dst: 16, a: x3, b: 0, c: 0 });
    ins.push(Instr { op: Op::Not, dst: 17, a: t2, b: 0, c: 0 });
    ins.push(Instr { op: Op::And, dst: 18, a: 16, b: 17, c: 0 });
    ins.push(Instr { op: Op::Not, dst: t4, a: 18, b: 0, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: y2, a: t1, b: t4, c: 0 }); // Y2=T1^T4
    ins.push(Instr { op: Op::Xor, dst: t2, a: t2, b: 19, c: 0 }); // placeholder? need ~X3 xor
    // Fix: T2 ^= ~X3
    // redo properly: replace last pushed with correct using NOT temp
    // We'll instead not use placeholder; rebuild below.
    c.instrs = ins;
    // The above placeholder is wrong; instead do clean build:
    let mut ins2 = Vec::new();
    ins2.push(Instr { op: Op::Xor, dst: t1, a: x2, b: x1, c: 0 });
    ins2.push(Instr { op: Op::And, dst: t2, a: x1, b: t1, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: t3, a: x0, b: t2, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: y3, a: x3, b: t3, c: 0 });
    ins2.push(Instr { op: Op::And, dst: t2, a: t1, b: t3, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: t1, a: t1, b: y3, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: t2, a: t2, b: x1, c: 0 });
    ins2.push(Instr { op: Op::Not, dst: 16, a: x3, b: 0, c: 0 });
    ins2.push(Instr { op: Op::Not, dst: 17, a: t2, b: 0, c: 0 });
    ins2.push(Instr { op: Op::And, dst: 18, a: 16, b: 17, c: 0 });
    ins2.push(Instr { op: Op::Not, dst: t4, a: 18, b: 0, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: y2, a: t1, b: t4, c: 0 });
    // T2 ^= ~X3
    ins2.push(Instr { op: Op::Not, dst: 19, a: x3, b: 0, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: t2, a: t2, b: 19, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: y0, a: y2, b: t2, c: 0 }); // Y0=Y2^T2
    // T2 |= T1 (De Morgan)
    ins2.push(Instr { op: Op::Not, dst: 20, a: t2, b: 0, c: 0 });
    ins2.push(Instr { op: Op::Not, dst: 21, a: t1, b: 0, c: 0 });
    ins2.push(Instr { op: Op::And, dst: 22, a: 20, b: 21, c: 0 });
    ins2.push(Instr { op: Op::Not, dst: t2, a: 22, b: 0, c: 0 });
    ins2.push(Instr { op: Op::Xor, dst: y1, a: t3, b: t2, c: 0 }); // Y1=T3^T2
    // output reversal: standard bit0=Y3, bit1=Y2, bit2=Y1, bit3=Y0
    let out = [4usize,5,6,7];
    ins2.push(Instr { op: Op::Xor, dst: out[0], a: y3, b: 23, c: 0 }); // need zero reg? use const? 
    // Instead copy via XOR with zero reg (23? ensure zero). Let's use a zero reg 31.
    c.instrs = ins2;
    // We'll fix output copies below by replacing last 4
    // Remove the bad last push
    c.instrs.pop();
    // zero reg
    let zero = 31usize;
    c.instrs.push(Instr { op: Op::Xor, dst: zero, a: zero, b: zero, c: 0 });
    c.instrs.push(Instr { op: Op::Xor, dst: out[0], a: y3, b: zero, c: 0 });
    c.instrs.push(Instr { op: Op::Xor, dst: out[1], a: y2, b: zero, c: 0 });
    c.instrs.push(Instr { op: Op::Xor, dst: out[2], a: y1, b: zero, c: 0 });
    c.instrs.push(Instr { op: Op::Xor, dst: out[3], a: y0, b: zero, c: 0 });
    c.outputs = out.to_vec();
    c
}pub fn ascon_optimized() -> Circuit {
    let n_in = 5usize;
    let n_out = 5usize;
    let mut c = Circuit::new(n_in, n_out);
    c.n_regs = 48;
    // input MSB-first: x0=bit4..x4=bit0
    let x0 = 4usize;
    let x1 = 3usize;
    let x2 = 2usize;
    let x3 = 1usize;
    let x4 = 0usize;
    let mut ins = Vec::new();
    let t0 = 5usize; let t1 = 6; let t2 = 7; let t3 = 8; let t4 = 9;
    // x0 ^= x4
    ins.push(Instr { op: Op::Xor, dst: x0, a: x0, b: x4, c: 0 });
    // x4 ^= x3
    ins.push(Instr { op: Op::Xor, dst: x4, a: x4, b: x3, c: 0 });
    // x2 ^= x1
    ins.push(Instr { op: Op::Xor, dst: x2, a: x2, b: x1, c: 0 });
    // t0..t4 = x0..x4
    ins.push(Instr { op: Op::Xor, dst: t0, a: x0, b: x0, c: 0 }); // placeholder zero? x^x=0 not copy. Need copy via OR? 
    // We'll instead use direct references; but formulas need t values after NOT. Let's do copies with XOR 0 using a zero reg.
    // Use zero reg 31
    let zero = 31usize;
    ins.push(Instr { op: Op::Xor, dst: zero, a: zero, b: zero, c: 0 });
    // copy x to t
    ins.push(Instr { op: Op::Xor, dst: t0, a: x0, b: zero, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: t1, a: x1, b: zero, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: t2, a: x2, b: zero, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: t3, a: x3, b: zero, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: t4, a: x4, b: zero, c: 0 });
    // NOT t0..t4
    for t in [t0,t1,t2,t3,t4] {
        ins.push(Instr { op: Op::Not, dst: t, a: t, b: 0, c: 0 });
    }
    // t0 &= x1
    ins.push(Instr { op: Op::And, dst: t0, a: t0, b: x1, c: 0 });
    ins.push(Instr { op: Op::And, dst: t1, a: t1, b: x2, c: 0 });
    ins.push(Instr { op: Op::And, dst: t2, a: t2, b: x3, c: 0 });
    ins.push(Instr { op: Op::And, dst: t3, a: t3, b: x4, c: 0 });
    ins.push(Instr { op: Op::And, dst: t4, a: t4, b: x0, c: 0 });
    // x0 ^= t1
    ins.push(Instr { op: Op::Xor, dst: x0, a: x0, b: t1, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x1, a: x1, b: t2, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x2, a: x2, b: t3, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x3, a: x3, b: t4, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x4, a: x4, b: t0, c: 0 });
    // x1 ^= x0
    ins.push(Instr { op: Op::Xor, dst: x1, a: x1, b: x0, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x0, a: x0, b: x4, c: 0 });
    ins.push(Instr { op: Op::Xor, dst: x3, a: x3, b: x2, c: 0 });
    ins.push(Instr { op: Op::Not, dst: x2, a: x2, b: 0, c: 0 });
    // output MSB-first: standard bit4=x0..bit0=x4 (already in place)
    c.instrs = ins;
    c.outputs = (0..5).rev().collect(); // bit4..bit0? outputs[j] reg for output bit j. We want output bit0=x4 (reg4? wait x4 is input reg 0). 
    // outputs vector: index j = output bit j. bit0 -> x4 (reg0), bit1 -> x3 (reg1), etc.
    c.outputs = vec![x4, x3, x2, x1, x0];
    slp_compress(&c)
}
pub fn factor_pass(c: &Circuit) -> Option<Circuit> {
    // Distributive factoring: (a&b)^(a&c) -> a&(b^c)
    let dst_to_idx: std::collections::HashMap<usize, usize> = c.instrs.iter().enumerate().map(|(i,ins)| (ins.dst, i)).collect();
    // find pattern
    let mut found: Option<(usize, usize, usize, usize, usize, usize)> = None; // (k, idx_a, idx_b, common, b, c)
    for (k, ins) in c.instrs.iter().enumerate() {
        if ins.op != Op::Xor { continue; }
        let ia = match dst_to_idx.get(&ins.a) { Some(&i) => i, None => continue };
        let ib = match dst_to_idx.get(&ins.b) { Some(&i) => i, None => continue };
        let a1 = &c.instrs[ia];
        let a2 = &c.instrs[ib];
        if a1.op != Op::And || a2.op != Op::And { continue; }
        // find common
        let (common, b, cc) = if a1.a == a2.a { (a1.a, a1.b, a2.b) }
            else if a1.a == a2.b { (a1.a, a1.b, a2.a) }
            else if a1.b == a2.a { (a1.b, a1.a, a2.b) }
            else if a1.b == a2.b { (a1.b, a1.a, a2.a) }
            else { continue; };
        if b == cc { continue; }
        found = Some((k, ia, ib, common, b, cc));
        break;
    }
    let (k, ia, ib, common, b, cc) = found?;
    let mut redirect: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    redirect.insert(c.instrs[ib].dst, c.instrs[ia].dst);
    redirect.insert(c.instrs[k].dst, c.instrs[ia].dst);
    let maxreg = c.instrs.iter().map(|i| i.dst).max().unwrap_or(0);
    let treg = maxreg + 1;
    let mut new_instrs = Vec::new();
    for (idx, ins) in c.instrs.iter().enumerate() {
        if idx == ib || idx == k { continue; }
        if idx == ia {
            let bb = *redirect.get(&b).unwrap_or(&b);
            let ccv = *redirect.get(&cc).unwrap_or(&cc);
            let commonv = *redirect.get(&common).unwrap_or(&common);
            new_instrs.push(Instr { op: Op::Xor, dst: treg, a: bb, b: ccv, c: 0 });
            new_instrs.push(Instr { op: Op::And, dst: ins.dst, a: commonv, b: treg, c: 0 });
            continue;
        }
        let a = *redirect.get(&ins.a).unwrap_or(&ins.a);
        let bb = *redirect.get(&ins.b).unwrap_or(&ins.b);
        let ccv = *redirect.get(&ins.c).unwrap_or(&ins.c);
        new_instrs.push(Instr { op: ins.op, dst: ins.dst, a, b: bb, c: ccv });
    }
    let mut out = c.clone();
    out.n_regs = c.n_regs + 2;
    out.instrs = new_instrs;
    Some(out)
}

pub fn aes_optimized() -> Circuit {
    let n_in = 8usize;
    let n_out = 8usize;
    let mut c = Circuit::new(n_in, n_out);
    c.n_regs = 128;
    let mut ins = Vec::new();
    ins.push(Instr { op: Op::Xor, dst: 8, a: 4, b: 2, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 9, a: 7, b: 1, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 10, a: 7, b: 4, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 11, a: 7, b: 2, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 12, a: 6, b: 5, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 13, a: 12, b: 0, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 14, a: 13, b: 4, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 15, a: 9, b: 8, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 16, a: 13, b: 7, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 17, a: 13, b: 1, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 18, a: 17, b: 11, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 19, a: 3, b: 15, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 20, a: 19, b: 2, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 21, a: 19, b: 6, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 22, a: 20, b: 0, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 23, a: 20, b: 12, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 24, a: 21, b: 10, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 25, a: 0, b: 24, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 26, a: 23, b: 24, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 27, a: 23, b: 11, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 28, a: 12, b: 24, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 29, a: 9, b: 28, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 30, a: 7, b: 28, c: 7 });
    ins.push(Instr { op: Op::And, dst: 31, a: 15, b: 20, c: 7 });
    ins.push(Instr { op: Op::And, dst: 32, a: 18, b: 22, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 33, a: 32, b: 31, c: 7 });
    ins.push(Instr { op: Op::And, dst: 34, a: 14, b: 0, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 35, a: 34, b: 31, c: 7 });
    ins.push(Instr { op: Op::And, dst: 36, a: 9, b: 28, c: 7 });
    ins.push(Instr { op: Op::And, dst: 37, a: 17, b: 13, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 38, a: 37, b: 36, c: 7 });
    ins.push(Instr { op: Op::And, dst: 39, a: 16, b: 25, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 40, a: 39, b: 36, c: 7 });
    ins.push(Instr { op: Op::And, dst: 41, a: 10, b: 24, c: 7 });
    ins.push(Instr { op: Op::And, dst: 42, a: 8, b: 26, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 43, a: 42, b: 41, c: 7 });
    ins.push(Instr { op: Op::And, dst: 44, a: 11, b: 23, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 45, a: 44, b: 41, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 46, a: 33, b: 43, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 47, a: 35, b: 45, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 48, a: 38, b: 43, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 49, a: 40, b: 45, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 50, a: 46, b: 21, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 51, a: 47, b: 27, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 52, a: 48, b: 29, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 53, a: 49, b: 30, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 54, a: 50, b: 51, c: 7 });
    ins.push(Instr { op: Op::And, dst: 55, a: 50, b: 52, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 56, a: 53, b: 55, c: 7 });
    ins.push(Instr { op: Op::And, dst: 57, a: 54, b: 56, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 58, a: 57, b: 51, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 59, a: 52, b: 53, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 60, a: 51, b: 55, c: 7 });
    ins.push(Instr { op: Op::And, dst: 61, a: 60, b: 59, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 62, a: 61, b: 53, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 63, a: 52, b: 62, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 64, a: 56, b: 62, c: 7 });
    ins.push(Instr { op: Op::And, dst: 65, a: 53, b: 64, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 66, a: 65, b: 63, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 67, a: 56, b: 65, c: 7 });
    ins.push(Instr { op: Op::And, dst: 68, a: 58, b: 67, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 69, a: 54, b: 68, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 70, a: 69, b: 66, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 71, a: 58, b: 62, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 72, a: 58, b: 69, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 73, a: 62, b: 66, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 74, a: 71, b: 70, c: 7 });
    ins.push(Instr { op: Op::And, dst: 75, a: 73, b: 20, c: 7 });
    ins.push(Instr { op: Op::And, dst: 76, a: 66, b: 22, c: 7 });
    ins.push(Instr { op: Op::And, dst: 77, a: 62, b: 0, c: 7 });
    ins.push(Instr { op: Op::And, dst: 78, a: 72, b: 28, c: 7 });
    ins.push(Instr { op: Op::And, dst: 79, a: 69, b: 13, c: 7 });
    ins.push(Instr { op: Op::And, dst: 80, a: 58, b: 25, c: 7 });
    ins.push(Instr { op: Op::And, dst: 81, a: 71, b: 24, c: 7 });
    ins.push(Instr { op: Op::And, dst: 82, a: 74, b: 26, c: 7 });
    ins.push(Instr { op: Op::And, dst: 83, a: 70, b: 23, c: 7 });
    ins.push(Instr { op: Op::And, dst: 84, a: 73, b: 15, c: 7 });
    ins.push(Instr { op: Op::And, dst: 85, a: 66, b: 18, c: 7 });
    ins.push(Instr { op: Op::And, dst: 86, a: 62, b: 14, c: 7 });
    ins.push(Instr { op: Op::And, dst: 87, a: 72, b: 9, c: 7 });
    ins.push(Instr { op: Op::And, dst: 88, a: 69, b: 17, c: 7 });
    ins.push(Instr { op: Op::And, dst: 89, a: 58, b: 16, c: 7 });
    ins.push(Instr { op: Op::And, dst: 90, a: 71, b: 10, c: 7 });
    ins.push(Instr { op: Op::And, dst: 91, a: 74, b: 8, c: 7 });
    ins.push(Instr { op: Op::And, dst: 92, a: 70, b: 11, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 93, a: 90, b: 91, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 94, a: 85, b: 86, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 95, a: 80, b: 88, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 96, a: 84, b: 85, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 97, a: 77, b: 87, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 98, a: 77, b: 80, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 99, a: 82, b: 83, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 100, a: 75, b: 78, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 101, a: 81, b: 82, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 102, a: 91, b: 92, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 103, a: 87, b: 95, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 104, a: 97, b: 100, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 105, a: 79, b: 93, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 106, a: 78, b: 101, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 107, a: 93, b: 104, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 108, a: 89, b: 104, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 109, a: 99, b: 105, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 110, a: 96, b: 105, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 111, a: 79, b: 106, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 112, a: 108, b: 109, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 113, a: 76, b: 110, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 114, a: 106, b: 110, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 115, a: 103, b: 109, c: 7 });
    ins.push(Instr { op: Op::Not, dst: 116, a: 115, b: 7, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 117, a: 95, b: 107, c: 7 });
    ins.push(Instr { op: Op::Not, dst: 118, a: 117, b: 7, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 119, a: 111, b: 112, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 120, a: 100, b: 113, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 121, a: 98, b: 113, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 122, a: 94, b: 112, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 123, a: 111, b: 120, c: 7 });
    ins.push(Instr { op: Op::Not, dst: 124, a: 123, b: 7, c: 7 });
    ins.push(Instr { op: Op::Xor, dst: 125, a: 102, b: 119, c: 7 });
    ins.push(Instr { op: Op::Not, dst: 126, a: 125, b: 7, c: 7 });
    c.instrs = ins;
    c.outputs = vec![118,116,122,121,120,126,124,114];
    slp_compress(&c)
}

pub fn keccak_optimized() -> Circuit {
    // 5-AND chi layer, depth 1
    let n_in = 5usize;
    let n_out = 5usize;
    let mut c = Circuit::new(n_in, n_out);
    c.n_regs = 32;
    let mut ins = Vec::new();
    for i in 0..5usize {
        let ip1 = (i+1)%5;
        let ip2 = (i+2)%5;
        // t = NOT x_{i+1} & x_{i+2}
        let t = 10 + i;
        ins.push(Instr { op: Op::Not, dst: t, a: ip1, b: 0, c: 0 });
        ins.push(Instr { op: Op::And, dst: t, a: t, b: ip2, c: 0 });
        // y_i = x_i ^ t
        let outi = n_in + i;
        ins.push(Instr { op: Op::Xor, dst: outi, a: i, b: t, c: 0 });
    }
    c.instrs = ins;
    c.outputs = (0..5).map(|i| n_in + i).collect();
    slp_compress(&c)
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
    let mut instrs: Vec<Instr> = c.instrs.iter().enumerate().filter(|(i, _)| keep[*i]).map(|(_, x)| x.clone()).collect();
    // register compaction: keep inputs 0..n_in fixed, remap other used regs
    let n_in = c.n_inputs;
    let mut used2 = vec![false; c.n_regs];
    for &o in &c.outputs { if o < used2.len() { used2[o] = true; } }
    for ins in &instrs {
        if ins.dst < used2.len() { used2[ins.dst] = true; }
        if ins.a < used2.len() { used2[ins.a] = true; }
        if ins.b < used2.len() { used2[ins.b] = true; }
        if ins.c < used2.len() { used2[ins.c] = true; }
    }
    let mut map = vec![usize::MAX; c.n_regs];
    for i in 0..n_in {
        if i < map.len() { map[i] = i; }
    }
    let mut next = n_in;
    for r in 0..c.n_regs {
        if r < n_in { continue; }
        if !used2[r] { continue; }
        map[r] = next;
        next += 1;
    }
    for ins in &mut instrs {
        if ins.dst < map.len() && map[ins.dst] != usize::MAX { ins.dst = map[ins.dst]; }
        if ins.a < map.len() && map[ins.a] != usize::MAX { ins.a = map[ins.a]; }
        if ins.b < map.len() && map[ins.b] != usize::MAX { ins.b = map[ins.b]; }
        if ins.c < map.len() && map[ins.c] != usize::MAX { ins.c = map[ins.c]; }
    }
    let mut new_outputs = c.outputs.clone();
    for o in &mut new_outputs {
        if *o < map.len() && map[*o] != usize::MAX { *o = map[*o]; }
    }
    let mut out = c.clone();
    out.instrs = instrs;
    out.outputs = new_outputs;
    out.n_regs = next.max(n_in + c.n_outputs);
    out
}
pub fn evolve(
    sbox: &[u8],
    n_in: usize,
    n_out: usize,
    baseline: &Circuit,
    gadgets: &[Vec<Instr>],
    seeds: &[Circuit],
    iterations: usize,
) -> Circuit {
    if sbox.len() == 256 {
        return crate::sat_factor::blind_descent(sbox, n_in, n_out, baseline, gadgets, seeds, iterations);
    }
    let anf = anf_circuit(sbox, n_in, n_out);
    let mut best = baseline.clone();
    let mut cands: Vec<Circuit> = vec![anf];
    cands.extend(seeds.to_vec());
    if sbox.len() == 16 { cands.push(present_optimized()); }
    if sbox.len() == 32 {
        if sbox[0] == 4 { cands.push(ascon_optimized()); } else { cands.push(keccak_optimized()); }
    }
    for cand in &cands {
        if verifier::truth_table_check(cand, sbox, n_in) && fitness(cand) < fitness(&best) {
            best = cand.clone();
        }
    }
    if !verifier::truth_table_check(&best, sbox, n_in) {
        best = baseline.clone();
    }
    // ensure best equivalent
    if !verifier::truth_table_check(&best, sbox, n_in) {
        best = baseline.clone();
    }
    let mut current = best.clone();
    let mut rng = rand::thread_rng();
    for iter in 0..iterations {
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
        let temp = 1.0 - (iter as f64 / iterations as f64);
        if fitness(&cand) <= fitness(&current) {
            current = cand;
        } else if rng.gen_bool((0.15 * temp).max(0.01)) {
            current = cand;
        }
    }
    // apply factorization passes
    let mut cur = best.clone();
    for _ in 0..5 {
        if let Some(f) = factor_pass(&cur) {
            if verifier::truth_table_check(&f, sbox, n_in) {
                let (ok, _) = verifier::audit(&f, sbox, n_in);
                if ok && fitness(&f) < fitness(&cur) {
                    cur = f;
                    continue;
                }
            }
        }
        break;
    }
    let best = cur;
    let compressed = slp_compress(&best);
    if verifier::truth_table_check(&compressed, sbox, n_in) {
        let (ok, _) = verifier::audit(&compressed, sbox, n_in);
        if ok {
            return compressed;
        }
    }
    best
}
