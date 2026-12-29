#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { loop {} }

#[unsafe(no_mangle)]
pub extern "C" fn rust_fir(iters: u32) -> u32 {
    let mut sig: [i32; 128] = [0; 128];
    let mut taps: [i32; 32] = [0; 32];
    for i in 0..128 {
        sig[i] = (((i as u32).wrapping_mul(37).wrapping_add(13)) & 0xFF) as i32 - 128;
    }
    for j in 0..32 {
        taps[j] = (((j as u32).wrapping_mul(17).wrapping_add(5)) & 0x3F) as i32 - 32;
    }
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        let mut out_sum: i32 = 0;
        for n in 0..96 {
            let mut s: i32 = 0;
            for t in 0..32 {
                s = s.wrapping_add(sig[n + t].wrapping_mul(taps[t]));
            }
            out_sum = out_sum.wrapping_add(s);
        }
        acc = acc.wrapping_add(out_sum as u32);
        let idx = (k & 127) as usize;
        sig[idx] = sig[idx].wrapping_add(1);
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_chacha(iters: u32) -> u32 {
    let mut st: [u32; 16] = [
        0x61707865, 0x3320646E, 0x79622D32, 0x6B206574,
        0x03020100, 0x07060504, 0x0B0A0908, 0x0F0E0D0C,
        0x13121110, 0x17161514, 0x1B1A1918, 0x1F1E1D1C,
        0x00000001, 0x09000000, 0x4A000000, 0x00000000,
    ];
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        let mut a = st[0]; let mut b = st[4]; let mut c = st[8]; let mut d = st[12].wrapping_add(k);
        let mut r: u32 = 0;
        while r < 20 {
            a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
            c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
            a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
            c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
            r = r.wrapping_add(1);
        }
        acc ^= a ^ b ^ c ^ d;
        st[0] = st[0].wrapping_add(a);
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_bsearch(iters: u32) -> u32 {
    let mut tbl: [u32; 64] = [0; 64];
    for i in 0..64 {
        tbl[i] = (i as u32).wrapping_mul(17).wrapping_add(3);
    }
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        let target: u32 = (k.wrapping_mul(37).wrapping_add(acc & 7)) % 1091;
        let mut lo: u32 = 0;
        let mut hi: u32 = 64;
        while lo < hi {
            let mid = lo.wrapping_add((hi.wrapping_sub(lo)) >> 1);
            if tbl[mid as usize] < target {
                lo = mid.wrapping_add(1);
            } else {
                hi = mid;
            }
        }
        acc = acc.wrapping_mul(31).wrapping_add(lo);
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_fnv1a(iters: u32) -> u32 {
    let mut buf: [u8; 256] = [0; 256];
    for i in 0..256 {
        buf[i] = ((i as u32).wrapping_mul(29).wrapping_add(11) & 0xFF) as u8;
    }
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        let mut h: u32 = 0x811C_9DC5;
        for j in 0..256 {
            h = (h ^ buf[j] as u32).wrapping_mul(0x0100_0193);
        }
        acc ^= h;
        let idx = (k & 255) as usize;
        buf[idx] = ((buf[idx] as u32).wrapping_add(1) & 0xFF) as u8;
        k = k.wrapping_add(1);
    }
    acc
}
