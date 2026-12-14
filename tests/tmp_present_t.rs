use packet_chess_pouw::evolution;
use packet_chess_pouw::sboxes;
use packet_chess_pouw::verifier;
#[test]
fn present_anf_t() {
    let sbox = sboxes::PRESENT_SBOX;
    let c = evolution::anf_circuit(&sbox, 4, 4);
    println!("ANF_AND={}", c.and_count());
    let (ok, r) = verifier::audit(&c, &sbox, 4);
    println!("AUDIT ok={} reason={} t={}", ok, r, verifier::welch_t(&c, &sbox, 4));
    let c2 = evolution::present_optimized();
    println!("OPT_AND={}", c2.and_count());
    let (ok2, r2) = verifier::audit(&c2, &sbox, 4);
    println!("AUDIT2 ok={} reason={} t={}", ok2, r2, verifier::welch_t(&c2, &sbox, 4));
}
