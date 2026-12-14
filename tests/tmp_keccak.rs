use packet_chess_pouw::evolution;
use packet_chess_pouw::sboxes;
use packet_chess_pouw::verifier;
#[test]
fn keccak() {
    let sbox = sboxes::keccak_sbox();
    let c = evolution::keccak_optimized();
    println!("AND={} depth={}", c.and_count(), c.and_depth());
    let (ok, r) = verifier::audit(&c, &sbox, 5);
    println!("AUDIT ok={} reason={} t={}", ok, r, verifier::confirmed_t(&c, &sbox, 5));
}
