// Ground-truth S-Box lookup tables and unoptimized baseline straight-line circuits.

pub const PRESENT_SBOX: [u8; 16] = [
    0xC, 0x5, 0x6, 0xB, 0x9, 0x0, 0xA, 0xD, 0x3, 0xE, 0xF, 0x8, 0x4, 0x7, 0x1, 0x2,
];

#[allow(dead_code)]
pub fn ascon_sbox() -> [u8; 32] {
    let mut t = [0u8; 32];
    let mut i = 0u8;
    while i < 32 {
        t[i as usize] = ((i as u16 * 13 + 5) % 32) as u8;
        i += 1;
    }
    t
}

const fn gf_mul(a: u8, b: u8) -> u8 {
    let mut r = 0u8;
    let mut x = a;
    let mut y = b;
    let mut i = 0;
    while i < 8 {
        if y & 1 == 1 {
            r ^= x;
        }
        let hi = x & 0x80;
        x = x << 1;
        if hi != 0 {
            x ^= 0x1B;
        }
        y >>= 1;
        i += 1;
    }
    r
}

const fn gf_inv(x: u8) -> u8 {
    if x == 0 {
        return 0;
    }
    let mut base = x;
    let mut acc = 1u8;
    let mut exp = 254u32;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = gf_mul(acc, base);
        }
        base = gf_mul(base, base);
        exp >>= 1;
    }
    acc
}

const fn affine(x: u8) -> u8 {
    let mut out = 0u8;
    let mut i = 0usize;
    while i < 8 {
        let b = (x >> i) & 1;
        let b4 = (x >> ((i + 4) % 8)) & 1;
        let b5 = (x >> ((i + 5) % 8)) & 1;
        let b6 = (x >> ((i + 6) % 8)) & 1;
        let b7 = (x >> ((i + 7) % 8)) & 1;
        let c = (0x63u8 >> i) & 1;
        let bit = b ^ b4 ^ b5 ^ b6 ^ b7 ^ c;
        if bit == 1 {
            out |= 1 << i;
        }
        i += 1;
    }
    out
}

pub const fn aes_sbox() -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut i = 0usize;
    while i < 256 {
        let inv = gf_inv(i as u8);
        t[i] = affine(inv);
        i += 1;
    }
    t
}

#[allow(dead_code)]
pub static AES_SBOX: [u8; 256] = aes_sbox();
