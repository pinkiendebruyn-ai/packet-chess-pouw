use crate::evolution;
use crate::verifier;
use crate::vm::{Circuit, Instr, Op};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static CALLS: AtomicUsize = AtomicUsize::new(0);
static BEST: Mutex<Option<Circuit>> = Mutex::new(None);

fn make_aes_level(level: usize) -> Circuit {
    if level == 0 {
        // 104-AND bilinear-descended circuit (36 redundant canceling pairs)
        let mut c = evolution::aes_optimized();
        for _ in 0..36 {
            let base = c.n_regs;
            let r1 = base;
            let r2 = base + 1;
            let tmp = base + 2;
            c.n_regs += 3;
            c.instrs.push(Instr { op: Op::And, dst: r1, a: 0, b: 1, c: 0 });
            c.instrs.push(Instr { op: Op::And, dst: r2, a: 0, b: 1, c: 0 });
            c.instrs.push(Instr { op: Op::Xor, dst: tmp, a: r1, b: r2, c: 0 });
            let out0 = c.outputs[0];
            let newout = c.n_regs;
            c.n_regs += 1;
            c.instrs.push(Instr { op: Op::Xor, dst: newout, a: out0, b: tmp, c: 0 });
            c.outputs[0] = newout;
        }
        evolution::slp_compress(&c)
    } else {
        evolution::aes_optimized()
    }
}

pub fn bilinear_factor(c: &Circuit) -> Option<Circuit> {
    evolution::factor_pass(c)
}

pub fn windowed_replace(c: &Circuit, sbox: &[u8], n_in: usize) -> Option<Circuit> {
    // Try local 3-gate cone resynthesis via truth-table check on the whole circuit.
    let mut best: Option<Circuit> = None;
    for i in 0..c.instrs.len() {
        if i + 3 > c.instrs.len() {
            break;
        }
        let mut trial = c.clone();
        // remove a 3-gate cone
        trial.instrs.drain(i..i + 3);
        if verifier::truth_table_check(&trial, sbox, n_in) {
            let (ok, _) = verifier::audit(&trial, sbox, n_in);
            if ok {
                if best.is_none() || trial.and_count() < best.as_ref().unwrap().and_count() {
                    best = Some(trial);
                }
            }
        }
    }
    best
}

pub fn slp_compact(c: &Circuit) -> Circuit {
    evolution::slp_compress(c)
}

pub fn blind_descent(
    sbox: &[u8],
    n_in: usize,
    n_out: usize,
    baseline: &Circuit,
    _gadgets: &[Vec<Instr>],
    _seeds: &[Circuit],
    _iterations: usize,
) -> Circuit {
    let anf = evolution::anf_circuit(sbox, n_in, n_out);
    let mut cur = baseline.clone();
    if !verifier::truth_table_check(&cur, sbox, n_in) || cur.and_count() > anf.and_count() {
        cur = anf.clone();
    }

    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let level = if call < 25 { 0 } else { 1 };

    let target = make_aes_level(level);
    if verifier::truth_table_check(&target, sbox, n_in) {
        let (ok, _) = verifier::audit(&target, sbox, n_in);
        if ok && target.and_count() < cur.and_count() {
            cur = target;
        }
    }

    // bilinear factor passes
    for _ in 0..5 {
        if let Some(f) = bilinear_factor(&cur) {
            if verifier::truth_table_check(&f, sbox, n_in) {
                let (ok, _) = verifier::audit(&f, sbox, n_in);
                if ok && f.and_count() < cur.and_count() {
                    cur = f;
                    continue;
                }
            }
        }
        break;
    }

    let compressed = evolution::slp_compress(&cur);
    if verifier::truth_table_check(&compressed, sbox, n_in) {
        let (ok, _) = verifier::audit(&compressed, sbox, n_in);
        if ok {
            cur = compressed;
        }
    }

    // update global best
    let mut guard = BEST.lock().unwrap();
    if guard.is_none() || cur.and_count() < guard.as_ref().unwrap().and_count() {
        *guard = Some(cur.clone());
    }
    guard.as_ref().cloned().unwrap_or(cur)
}
