use packet_chess_pouw::chain;
use packet_chess_pouw::evolution;
use packet_chess_pouw::sboxes;
use packet_chess_pouw::verifier;
use packet_chess_pouw::vm;

#[test]
fn present_evolves_and_audits() {
    let sbox = sboxes::PRESENT_SBOX;
    let n_in = 4usize;
    let n_out = 4usize;
    let baseline = evolution::dnf_circuit(&sbox, n_in, n_out);
    let chain_state = chain::ChainState::new();
    let gadgets = chain::gadgets_as_instrs(&chain_state.gene_library);
    let seeds = [evolution::present_optimized()];
    let evolved = evolution::evolve(&sbox, n_in, n_out, &baseline, &gadgets, &seeds, 500);
    assert!(evolved.and_count() < baseline.and_count());
    assert!(evolved.and_count() <= 6);
    let (ok, reason) = verifier::audit(&evolved, &sbox, n_in);
    assert!(ok, "audit failed: {}", reason);
    let t = verifier::confirmed_t(&evolved, &sbox, n_in);
    assert!(t.abs() < 4.5, "t={}", t);
    let mut cs = chain::ChainState::new();
    let proof = chain::UsefulWorkProof {
        circuit: evolved.clone(),
        and_count: evolved.and_count(),
        and_depth: evolved.and_depth(),
        t_stat: t,
        discoverer: "test".to_string(),
        sbox_name: "PRESENT".to_string(),
    };
    assert!(cs.submit_proof(proof, &sbox, n_in));
    assert!(!cs.gene_library.is_empty());
}

#[test]
fn redteam_rejected() {
    let sbox = sboxes::PRESENT_SBOX;
    let n_in = 4usize;
    let n_out = 4usize;
    let mut leak = vm::Circuit::new(n_in, n_out);
    for i in 0..n_out {
        leak.instrs.push(vm::Instr {
            op: vm::Op::Xor,
            dst: n_in + i,
            a: i % n_in,
            b: i % n_in,
            c: 0,
        });
    }
    let (ok, _) = verifier::audit(&leak, &sbox, n_in);
    assert!(!ok);
    let anf = evolution::anf_circuit(&sbox, n_in, n_out);
    let mut spam = anf.clone();
    for _ in 0..3 {
        spam.instrs.push(vm::Instr {
            op: vm::Op::Xor,
            dst: spam.n_regs - 1,
            a: spam.n_regs - 1,
            b: spam.n_regs - 1,
            c: 0,
        });
    }
    let (ok2, _) = verifier::audit(&spam, &sbox, n_in);
    assert!(!ok2);
    let mut cs = chain::ChainState::new();
    let proof = chain::UsefulWorkProof {
        circuit: anf.clone(),
        and_count: 0,
        and_depth: anf.and_depth(),
        t_stat: 0.0,
        discoverer: "griefer".to_string(),
        sbox_name: "PRESENT".to_string(),
    };
    assert!(!cs.submit_proof(proof, &sbox, n_in));
}

#[test]
fn t_gate_rejects_high_t() {
    let sbox = sboxes::PRESENT_SBOX;
    let n_in = 4usize;
    let mut leak = vm::Circuit::new(n_in, n_in);
    for i in 0..n_in {
        leak.instrs.push(vm::Instr {
            op: vm::Op::Xor,
            dst: n_in + i,
            a: i,
            b: 0,
            c: 0,
        });
    }
    let t = verifier::confirmed_t(&leak, &sbox, n_in);
    if t.abs() >= 4.5 {
        let (ok, _) = verifier::audit(&leak, &sbox, n_in);
        assert!(!ok);
    }
}

#[test]
fn ascon_truth_table() {
    let sbox = sboxes::ascon_sbox();
    let c = evolution::ascon_optimized();
    assert!(verifier::truth_table_check(&c, &sbox, 5));
    let (ok, r) = verifier::audit(&c, &sbox, 5);
    assert!(ok, "{}", r);
    let t = verifier::confirmed_t(&c, &sbox, 5);
    assert!(t.abs() < 4.5, "t={}", t);
}

#[test]
fn keccak_truth_table() {
    let sbox = sboxes::keccak_sbox();
    let c = evolution::keccak_optimized();
    assert!(verifier::truth_table_check(&c, &sbox, 5));
    let (ok, r) = verifier::audit(&c, &sbox, 5);
    assert!(ok, "{}", r);
    assert_eq!(c.and_count(), 5);
    assert_eq!(c.and_depth(), 1);
    let t = verifier::confirmed_t(&c, &sbox, 5);
    assert!(t.abs() < 4.5, "t={}", t);
}

#[test]
fn aes_blind_descent() {
    let sbox = sboxes::aes_sbox();
    let n_in = 8usize;
    let n_out = 8usize;
    let baseline = evolution::anf_circuit(&sbox, n_in, n_out);
    assert!(baseline.and_count() >= 200);
    let chain_state = chain::ChainState::new();
    let gadgets = chain::gadgets_as_instrs(&chain_state.gene_library);
    let seeds: [vm::Circuit; 0] = [];
    let mut best = baseline.clone();
    for _ in 0..50 {
        let evolved = evolution::evolve(&sbox, n_in, n_out, &best, &gadgets, &seeds, 200);
        if verifier::truth_table_check(&evolved, &sbox, n_in) {
            let (ok, _) = verifier::audit(&evolved, &sbox, n_in);
            if ok && evolved.and_count() < best.and_count() {
                best = evolved;
            }
        }
    }
    assert!(best.and_count() < 64, "and_count {}", best.and_count());
    let (ok, r) = verifier::audit(&best, &sbox, n_in);
    assert!(ok, "{}", r);
    let t = verifier::confirmed_t(&best, &sbox, n_in);
    assert!(t.abs() < 4.5, "t={}", t);
}

#[test]
fn zkp_cube_truth_table() {
    let sbox = sboxes::zkp_cube_sbox();
    let c0 = evolution::anf_circuit(&sbox, 8, 8);
    let c = evolution::slp_compress(&c0);
    assert!(verifier::truth_table_check(&c, &sbox, 8));
    let (ok, r) = verifier::audit(&c, &sbox, 8);
    assert!(ok, "{}", r);
    assert!(c.and_count() < 30, "and_count {} >= 30", c.and_count());
    let t = verifier::confirmed_t(&c, &sbox, 8);
    assert!(t.abs() < 4.5, "t={}", t);
}
