use packet_chess_pouw::evolution;
use packet_chess_pouw::sboxes;
use packet_chess_pouw::verifier;
#[test]
fn ascon_eq() {
    let sbox = sboxes::ascon_sbox();
    let c = evolution::ascon_optimized();
    println!("ASCAN_AND={}", c.and_count());
    let (ok, r) = verifier::audit(&c, &sbox, 5);
    println!("AUDIT ok={} reason={} t={}", ok, r, verifier::welch_t(&c, &sbox, 5));
}
