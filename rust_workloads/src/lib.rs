#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { loop {} }

static FIR_W: [i32; 128] = [
    -27, -37, -30, -6, -29, -35, -24, 4, -15, -17, -2, -34, -49, -47, -28, -56,
    -67, -61, -38, -62, -69, -59, -32, -52, -55, -41, -10, -26, -25, -7, -36, -48,
    -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48,
    -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48,
    -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48,
    -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48, -48,
    -21, -11, -18, -42, -19, -13, -24, -52, -33, -31, -46, -14, 1, -1, -20, 8,
    19, 13, -10, 14, 21, 11, -16, 4, 7, -7, -38, -22, -23, -41, -12, 0,
];

#[unsafe(no_mangle)]
pub extern "C" fn rust_fir(iters: u32) -> u32 {
    let mut sig: [i32; 128] = [0; 128];
    for i in 0..128 {
        sig[i] = (((i as u32).wrapping_mul(37).wrapping_add(13)) & 0xFF) as i32 - 128;
    }
    let mut out_sum: i32 = 0;
    out_sum = out_sum.wrapping_add(sig[20].wrapping_mul(-69));
    out_sum = out_sum.wrapping_add(sig[16].wrapping_mul(-67));
    out_sum = out_sum.wrapping_add(sig[19].wrapping_mul(-62));
    out_sum = out_sum.wrapping_add(sig[17].wrapping_mul(-61));
    out_sum = out_sum.wrapping_add(sig[21].wrapping_mul(-59));
    out_sum = out_sum.wrapping_add(sig[15].wrapping_mul(-56));
    out_sum = out_sum.wrapping_add(sig[24].wrapping_mul(-55));
    let g7: i32 = sig[23].wrapping_add(sig[103]);
    out_sum = out_sum.wrapping_add(g7.wrapping_mul(-52));
    out_sum = out_sum.wrapping_add(sig[12].wrapping_mul(-49));
    let g9: i32 = sig[31].wrapping_add(sig[32]).wrapping_add(sig[33]).wrapping_add(sig[34]).wrapping_add(sig[35]).wrapping_add(sig[36]).wrapping_add(sig[37]).wrapping_add(sig[38]).wrapping_add(sig[39]).wrapping_add(sig[40]).wrapping_add(sig[41]).wrapping_add(sig[42]).wrapping_add(sig[43]).wrapping_add(sig[44]).wrapping_add(sig[45]).wrapping_add(sig[46]).wrapping_add(sig[47]).wrapping_add(sig[48]).wrapping_add(sig[49]).wrapping_add(sig[50]).wrapping_add(sig[51]).wrapping_add(sig[52]).wrapping_add(sig[53]).wrapping_add(sig[54]).wrapping_add(sig[55]).wrapping_add(sig[56]).wrapping_add(sig[57]).wrapping_add(sig[58]).wrapping_add(sig[59]).wrapping_add(sig[60]).wrapping_add(sig[61]).wrapping_add(sig[62]).wrapping_add(sig[63]).wrapping_add(sig[64]).wrapping_add(sig[65]).wrapping_add(sig[66]).wrapping_add(sig[67]).wrapping_add(sig[68]).wrapping_add(sig[69]).wrapping_add(sig[70]).wrapping_add(sig[71]).wrapping_add(sig[72]).wrapping_add(sig[73]).wrapping_add(sig[74]).wrapping_add(sig[75]).wrapping_add(sig[76]).wrapping_add(sig[77]).wrapping_add(sig[78]).wrapping_add(sig[79]).wrapping_add(sig[80]).wrapping_add(sig[81]).wrapping_add(sig[82]).wrapping_add(sig[83]).wrapping_add(sig[84]).wrapping_add(sig[85]).wrapping_add(sig[86]).wrapping_add(sig[87]).wrapping_add(sig[88]).wrapping_add(sig[89]).wrapping_add(sig[90]).wrapping_add(sig[91]).wrapping_add(sig[92]).wrapping_add(sig[93]).wrapping_add(sig[94]).wrapping_add(sig[95]);
    out_sum = out_sum.wrapping_add(g9.wrapping_mul(-48));
    out_sum = out_sum.wrapping_add(sig[13].wrapping_mul(-47));
    out_sum = out_sum.wrapping_add(sig[106].wrapping_mul(-46));
    out_sum = out_sum.wrapping_add(sig[99].wrapping_mul(-42));
    let g13: i32 = sig[25].wrapping_add(sig[125]);
    out_sum = out_sum.wrapping_add(g13.wrapping_mul(-41));
    let g14: i32 = sig[18].wrapping_add(sig[122]);
    out_sum = out_sum.wrapping_add(g14.wrapping_mul(-38));
    out_sum = out_sum.wrapping_add(sig[1].wrapping_mul(-37));
    out_sum = out_sum.wrapping_add(sig[30].wrapping_mul(-36));
    out_sum = out_sum.wrapping_add(sig[5].wrapping_mul(-35));
    out_sum = out_sum.wrapping_add(sig[11].wrapping_mul(-34));
    out_sum = out_sum.wrapping_add(sig[104].wrapping_mul(-33));
    out_sum = out_sum.wrapping_add(sig[22].wrapping_mul(-32));
    out_sum = out_sum.wrapping_add(sig[105].wrapping_mul(-31));
    out_sum = out_sum.wrapping_add(sig[2].wrapping_mul(-30));
    out_sum = out_sum.wrapping_add(sig[4].wrapping_mul(-29));
    out_sum = out_sum.wrapping_add(sig[14].wrapping_mul(-28));
    out_sum = out_sum.wrapping_add(sig[0].wrapping_mul(-27));
    out_sum = out_sum.wrapping_add(sig[27].wrapping_mul(-26));
    out_sum = out_sum.wrapping_add(sig[28].wrapping_mul(-25));
    let g28: i32 = sig[6].wrapping_add(sig[102]);
    out_sum = out_sum.wrapping_add(g28.wrapping_mul(-24));
    out_sum = out_sum.wrapping_add(sig[124].wrapping_mul(-23));
    out_sum = out_sum.wrapping_add(sig[123].wrapping_mul(-22));
    out_sum = out_sum.wrapping_add(sig[96].wrapping_mul(-21));
    out_sum = out_sum.wrapping_add(sig[110].wrapping_mul(-20));
    out_sum = out_sum.wrapping_add(sig[100].wrapping_mul(-19));
    out_sum = out_sum.wrapping_add(sig[98].wrapping_mul(-18));
    out_sum = out_sum.wrapping_add(sig[9].wrapping_mul(-17));
    out_sum = out_sum.wrapping_add(sig[118].wrapping_mul(-16));
    out_sum = out_sum.wrapping_add(sig[8].wrapping_mul(-15));
    out_sum = out_sum.wrapping_add(sig[107].wrapping_mul(-14));
    out_sum = out_sum.wrapping_add(sig[101].wrapping_mul(-13));
    out_sum = out_sum.wrapping_add(sig[126].wrapping_mul(-12));
    out_sum = out_sum.wrapping_add(sig[97].wrapping_mul(-11));
    let g42: i32 = sig[26].wrapping_add(sig[114]);
    out_sum = out_sum.wrapping_add(g42.wrapping_mul(-10));
    let g43: i32 = sig[29].wrapping_add(sig[121]);
    out_sum = out_sum.wrapping_add(g43.wrapping_mul(-7));
    out_sum = out_sum.wrapping_add(sig[3].wrapping_mul(-6));
    out_sum = out_sum.wrapping_add(sig[10].wrapping_mul(-2));
    out_sum = out_sum.wrapping_add(sig[109].wrapping_mul(-1));
    out_sum = out_sum.wrapping_add(sig[108].wrapping_mul(1));
    let g48: i32 = sig[7].wrapping_add(sig[119]);
    out_sum = out_sum.wrapping_add(g48.wrapping_mul(4));
    out_sum = out_sum.wrapping_add(sig[120].wrapping_mul(7));
    out_sum = out_sum.wrapping_add(sig[111].wrapping_mul(8));
    out_sum = out_sum.wrapping_add(sig[117].wrapping_mul(11));
    out_sum = out_sum.wrapping_add(sig[113].wrapping_mul(13));
    out_sum = out_sum.wrapping_add(sig[115].wrapping_mul(14));
    out_sum = out_sum.wrapping_add(sig[112].wrapping_mul(19));
    out_sum = out_sum.wrapping_add(sig[116].wrapping_mul(21));
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        acc = acc.wrapping_add(out_sum as u32);
        let m = (k & 127) as usize;
        sig[m] = sig[m].wrapping_add(1);
        out_sum = out_sum.wrapping_add(FIR_W[m]);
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
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(16);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(12);
        a = a.wrapping_add(b); d = (d ^ a).rotate_left(8);
        c = c.wrapping_add(d); b = (b ^ c).rotate_left(7);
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
        let mut lo: usize = 0;
        if tbl[(lo + 32) & 63] < target { lo += 32; }
        if tbl[(lo + 16) & 63] < target { lo += 16; }
        if tbl[(lo + 8) & 63] < target { lo += 8; }
        if tbl[(lo + 4) & 63] < target { lo += 4; }
        if tbl[(lo + 2) & 63] < target { lo += 2; }
        if tbl[(lo + 1) & 63] < target { lo += 1; }
        if tbl[lo & 63] < target { lo += 1; }
        acc = acc.wrapping_mul(31).wrapping_add(lo as u32);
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
        h = (h ^ buf[0] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[1] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[2] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[3] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[4] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[5] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[6] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[7] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[8] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[9] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[10] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[11] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[12] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[13] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[14] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[15] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[16] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[17] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[18] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[19] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[20] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[21] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[22] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[23] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[24] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[25] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[26] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[27] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[28] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[29] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[30] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[31] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[32] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[33] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[34] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[35] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[36] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[37] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[38] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[39] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[40] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[41] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[42] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[43] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[44] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[45] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[46] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[47] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[48] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[49] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[50] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[51] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[52] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[53] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[54] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[55] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[56] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[57] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[58] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[59] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[60] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[61] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[62] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[63] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[64] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[65] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[66] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[67] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[68] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[69] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[70] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[71] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[72] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[73] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[74] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[75] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[76] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[77] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[78] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[79] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[80] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[81] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[82] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[83] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[84] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[85] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[86] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[87] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[88] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[89] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[90] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[91] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[92] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[93] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[94] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[95] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[96] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[97] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[98] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[99] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[100] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[101] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[102] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[103] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[104] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[105] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[106] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[107] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[108] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[109] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[110] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[111] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[112] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[113] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[114] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[115] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[116] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[117] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[118] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[119] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[120] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[121] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[122] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[123] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[124] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[125] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[126] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[127] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[128] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[129] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[130] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[131] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[132] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[133] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[134] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[135] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[136] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[137] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[138] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[139] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[140] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[141] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[142] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[143] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[144] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[145] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[146] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[147] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[148] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[149] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[150] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[151] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[152] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[153] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[154] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[155] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[156] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[157] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[158] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[159] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[160] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[161] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[162] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[163] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[164] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[165] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[166] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[167] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[168] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[169] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[170] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[171] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[172] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[173] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[174] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[175] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[176] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[177] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[178] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[179] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[180] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[181] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[182] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[183] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[184] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[185] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[186] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[187] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[188] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[189] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[190] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[191] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[192] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[193] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[194] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[195] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[196] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[197] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[198] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[199] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[200] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[201] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[202] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[203] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[204] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[205] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[206] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[207] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[208] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[209] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[210] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[211] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[212] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[213] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[214] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[215] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[216] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[217] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[218] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[219] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[220] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[221] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[222] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[223] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[224] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[225] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[226] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[227] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[228] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[229] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[230] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[231] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[232] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[233] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[234] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[235] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[236] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[237] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[238] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[239] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[240] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[241] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[242] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[243] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[244] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[245] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[246] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[247] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[248] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[249] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[250] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[251] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[252] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[253] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[254] as u32).wrapping_mul(0x0100_0193);
        h = (h ^ buf[255] as u32).wrapping_mul(0x0100_0193);
        acc ^= h;
        let m = (k & 255) as usize;
        buf[m] = ((buf[m] as u32).wrapping_add(1) & 0xFF) as u8;
        k = k.wrapping_add(1);
    }
    acc
}
