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
    let evolved = evolution::evolve(&sbox, n_in, n_out, &baseline, &gadgets, 500);
    assert!(evolved.and_count() < baseline.and_count(), "and_count {} not < {}", evolved.and_count(), baseline.and_count());
    assert!(evolved.and_count() <= 6, "and_count {} > 6", evolved.and_count());
    let (ok, reason) = verifier::audit(&evolved, &sbox, n_in);
    assert!(ok, "audit failed: {}", reason);
    let t = verifier::welch_t(&evolved, &sbox, n_in);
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
    // side-channel leak (fails equivalence)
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
    // Goodhart no-op spam (dead code)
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
    // invalid board griefer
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
