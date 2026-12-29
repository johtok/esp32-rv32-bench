#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! { loop {} }

static HIGHEST_PRIO_LUT: [u8; 256] = [
    0u8, 0u8, 1u8, 1u8, 2u8, 2u8, 2u8, 2u8, 3u8, 3u8, 3u8, 3u8, 3u8, 3u8, 3u8, 3u8,
    4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8, 4u8,
    5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8,
    5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8, 5u8,
    6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8,
    6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8,
    6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8,
    6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8, 6u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
    7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8, 7u8,
];

#[derive(Copy, Clone)]
struct Act {
    task_id: u8,
    payload: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_rtic_naive(iters: u32) -> u32 {
    let prios: [u8; 4] = [0, 1, 3, 5];
    let res_ceil: [u8; 2] = [3, 5];
    let empty = Act { task_id: 0, payload: 0 };
    let mut heads: [usize; 8] = [0; 8];
    let mut tails: [usize; 8] = [0; 8];
    let mut lens: [usize; 8] = [0; 8];
    let q0: [Act; 16] = [empty; 16];
    let mut q1: [Act; 16] = [empty; 16];
    let mut q3: [Act; 16] = [empty; 16];
    let mut q5: [Act; 16] = [empty; 16];
    let mut ready_mask: u8 = 0;
    let mut active_ceil: u8 = 0;
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        let t1 = tails[1];
        q1[t1] = Act { task_id: 1, payload: k.wrapping_add(10).wrapping_add(acc & 3) };
        tails[1] = (t1 + 1) % 16; lens[1] += 1; ready_mask |= 1 << 1;
        let t3 = tails[3];
        q3[t3] = Act { task_id: 2, payload: k.wrapping_add(20) };
        tails[3] = (t3 + 1) % 16; lens[3] += 1; ready_mask |= 1 << 3;
        let t5 = tails[5];
        q5[t5] = Act { task_id: 3, payload: k.wrapping_add(30) };
        tails[5] = (t5 + 1) % 16; lens[5] += 1; ready_mask |= 1 << 5;
        let t1b = tails[1];
        q1[t1b] = Act { task_id: 1, payload: k.wrapping_add(40) };
        tails[1] = (t1b + 1) % 16; lens[1] += 1;

        let mut dispatched: u32 = 0;
        while dispatched < 4 {
            let mut chosen: u8 = 0;
            let mut p: u8 = 7;
            while p > active_ceil {
                if (ready_mask & (1 << p)) != 0 && lens[p as usize] > 0 {
                    chosen = p; break;
                }
                p = p.wrapping_sub(1);
            }
            if chosen == 0 { break; }
            let act = if chosen == 1 {
                let h = heads[1]; let a = q1[h]; heads[1] = (h + 1) % 16; lens[1] -= 1;
                if lens[1] == 0 { ready_mask &= !(1 << 1); }
                a
            } else if chosen == 3 {
                let h = heads[3]; let a = q3[h]; heads[3] = (h + 1) % 16; lens[3] -= 1;
                if lens[3] == 0 { ready_mask &= !(1 << 3); }
                a
            } else if chosen == 5 {
                let h = heads[5]; let a = q5[h]; heads[5] = (h + 1) % 16; lens[5] -= 1;
                if lens[5] == 0 { ready_mask &= !(1 << 5); }
                a
            } else { q0[0] };
            let prev = active_ceil;
            if chosen > active_ceil { active_ceil = chosen; }
            let rc = res_ceil[(act.task_id & 1) as usize];
            let prev_lock = active_ceil;
            if rc > active_ceil { active_ceil = rc; }
            acc = acc.wrapping_mul(31).wrapping_add(act.payload).wrapping_add(active_ceil as u32).wrapping_add(prios[act.task_id as usize] as u32);
            active_ceil = prev_lock; active_ceil = prev;
            dispatched = dispatched.wrapping_add(1);
        }
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_rtic_v3(iters: u32) -> u32 {
    let mut q1: [u32; 16] = [0; 16];
    let mut q3: [u32; 16] = [0; 16];
    let mut q5: [u32; 16] = [0; 16];
    let mut h1: u32 = 0; let mut t1: u32 = 0;
    let mut h3: u32 = 0; let mut t3: u32 = 0;
    let mut h5: u32 = 0; let mut t5: u32 = 0;
    let mut ready_mask: u32 = 0;
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        q1[t1 as usize] = k.wrapping_add(10).wrapping_add(acc & 3); t1 = t1.wrapping_add(1) & 15;
        q3[t3 as usize] = k.wrapping_add(20); t3 = t3.wrapping_add(1) & 15;
        q5[t5 as usize] = k.wrapping_add(30); t5 = t5.wrapping_add(1) & 15;
        q1[t1 as usize] = k.wrapping_add(40); t1 = t1.wrapping_add(1) & 15;
        ready_mask |= 0x2A;
        if (ready_mask & 0x20) != 0 {
            while h5 != t5 {
                let p = q5[h5 as usize]; h5 = h5.wrapping_add(1) & 15;
                acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(10));
            }
            ready_mask &= 0xDF;
        }
        if (ready_mask & 0x08) != 0 {
            while h3 != t3 {
                let p = q3[h3 as usize]; h3 = h3.wrapping_add(1) & 15;
                acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(6));
            }
            ready_mask &= 0xF7;
        }
        if (ready_mask & 0x02) != 0 {
            while h1 != t1 {
                let p = q1[h1 as usize]; h1 = h1.wrapping_add(1) & 15;
                acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(6));
            }
            ready_mask &= 0xFD;
        }
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_rtic_v4(iters: u32) -> u32 {
    let mut q1: [u32; 4] = [0; 4];
    let mut q3: [u32; 4] = [0; 4];
    let mut q5: [u32; 4] = [0; 4];
    let mut h1: u32 = 0; let mut t1: u32 = 0;
    let mut h3: u32 = 0; let mut t3: u32 = 0;
    let mut h5: u32 = 0; let mut t5: u32 = 0;
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k < iters {
        q1[(t1 & 3) as usize] = k.wrapping_add(10).wrapping_add(acc & 3); t1 = t1.wrapping_add(1);
        q3[(t3 & 3) as usize] = k.wrapping_add(20); t3 = t3.wrapping_add(1);
        q5[(t5 & 3) as usize] = k.wrapping_add(30); t5 = t5.wrapping_add(1);
        q1[(t1 & 3) as usize] = k.wrapping_add(40); t1 = t1.wrapping_add(1);
        while h5 != t5 {
            let p = q5[(h5 & 3) as usize]; h5 = h5.wrapping_add(1);
            acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(10));
        }
        while h3 != t3 {
            let p = q3[(h3 & 3) as usize]; h3 = h3.wrapping_add(1);
            acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(6));
        }
        while h1 != t1 {
            let p = q1[(h1 & 3) as usize]; h1 = h1.wrapping_add(1);
            acc = acc.wrapping_mul(31).wrapping_add(p.wrapping_add(6));
        }
        k = k.wrapping_add(1);
    }
    acc
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_rtic_v5(iters: u32) -> u32 {
    let mut acc: u32 = 0;
    let mut k: u32 = 0;
    while k.wrapping_add(15) < iters {
        let q1_0_0 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_0 = k.wrapping_add(20);
        let q5_0 = k.wrapping_add(30);
        let q1_1_0 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_0.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_0.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_0.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_0.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_1 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_1 = k.wrapping_add(20);
        let q5_1 = k.wrapping_add(30);
        let q1_1_1 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_1.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_1.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_1.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_1.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_2 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_2 = k.wrapping_add(20);
        let q5_2 = k.wrapping_add(30);
        let q1_1_2 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_2.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_2.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_2.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_2.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_3 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_3 = k.wrapping_add(20);
        let q5_3 = k.wrapping_add(30);
        let q1_1_3 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_3.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_3.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_3.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_3.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_4 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_4 = k.wrapping_add(20);
        let q5_4 = k.wrapping_add(30);
        let q1_1_4 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_4.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_4.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_4.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_4.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_5 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_5 = k.wrapping_add(20);
        let q5_5 = k.wrapping_add(30);
        let q1_1_5 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_5.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_5.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_5.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_5.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_6 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_6 = k.wrapping_add(20);
        let q5_6 = k.wrapping_add(30);
        let q1_1_6 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_6.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_6.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_6.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_6.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_7 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_7 = k.wrapping_add(20);
        let q5_7 = k.wrapping_add(30);
        let q1_1_7 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_7.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_7.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_7.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_7.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_8 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_8 = k.wrapping_add(20);
        let q5_8 = k.wrapping_add(30);
        let q1_1_8 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_8.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_8.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_8.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_8.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_9 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_9 = k.wrapping_add(20);
        let q5_9 = k.wrapping_add(30);
        let q1_1_9 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_9.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_9.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_9.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_9.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_10 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_10 = k.wrapping_add(20);
        let q5_10 = k.wrapping_add(30);
        let q1_1_10 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_10.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_10.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_10.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_10.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_11 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_11 = k.wrapping_add(20);
        let q5_11 = k.wrapping_add(30);
        let q1_1_11 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_11.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_11.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_11.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_11.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_12 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_12 = k.wrapping_add(20);
        let q5_12 = k.wrapping_add(30);
        let q1_1_12 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_12.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_12.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_12.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_12.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_13 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_13 = k.wrapping_add(20);
        let q5_13 = k.wrapping_add(30);
        let q1_1_13 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_13.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_13.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_13.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_13.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_14 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_14 = k.wrapping_add(20);
        let q5_14 = k.wrapping_add(30);
        let q1_1_14 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_14.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_14.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_14.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_14.wrapping_add(6));
        k = k.wrapping_add(1);
        let q1_0_15 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3_15 = k.wrapping_add(20);
        let q5_15 = k.wrapping_add(30);
        let q1_1_15 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5_15.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3_15.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0_15.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1_15.wrapping_add(6));
        k = k.wrapping_add(1);
    }
    while k < iters {
        let q1_0 = k.wrapping_add(10).wrapping_add(acc & 3);
        let q3 = k.wrapping_add(20);
        let q5 = k.wrapping_add(30);
        let q1_1 = k.wrapping_add(40);
        acc = acc.wrapping_mul(31).wrapping_add(q5.wrapping_add(10));
        acc = acc.wrapping_mul(31).wrapping_add(q3.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_0.wrapping_add(6));
        acc = acc.wrapping_mul(31).wrapping_add(q1_1.wrapping_add(6));
        k = k.wrapping_add(1);
    }
    acc
}
