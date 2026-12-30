// Measures, on the machine it runs on:
//  1. one dependent integer add (1 cycle on this core per Intel), used as the clock reference
//  2. load-to-use latency by pointer chasing a random cycle of 64-byte lines, per working-set size
//  3. the same additions over one matrix, walked along rows and then down columns
// Build: rustc -O latency.rs
use std::arch::asm;
use std::hint::black_box;
use std::time::Instant;

#[repr(align(64))]
#[derive(Clone, Copy)]
struct Line { next: usize, _pad: [usize; 7] }

fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] }

fn add_ns() -> f64 {
    const N: u64 = 20_000_000;
    let (mut x, y, mut n) = (0u64, black_box(3u64), N);
    let t = Instant::now();
    unsafe {
        asm!("2:",
             "add {x}, {y}", "add {x}, {y}", "add {x}, {y}", "add {x}, {y}", "add {x}, {y}",
             "add {x}, {y}", "add {x}, {y}", "add {x}, {y}", "add {x}, {y}", "add {x}, {y}",
             "dec {n}", "jnz 2b", x = inout(reg) x, y = in(reg) y, n = inout(reg) n);
    }
    black_box((x, n));
    t.elapsed().as_nanos() as f64 / (N as f64 * 10.0)
}

fn chase_ns(bytes: usize, seed: &mut u64) -> f64 {
    let n = bytes / 64;
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() { // Fisher-Yates with xorshift
        *seed ^= *seed << 13; *seed ^= *seed >> 7; *seed ^= *seed << 17;
        order.swap(i, (*seed % (i as u64 + 1)) as usize);
    }
    let mut a = vec![Line { next: 0, _pad: [0; 7] }; n];
    let base = a.as_ptr() as usize;
    for i in 0..n { a[order[i]].next = base + order[(i + 1) % n] * 64; }
    let mut p = base + order[0] * 64;
    let steps = 4_000_000usize.max(n);
    for _ in 0..n.min(steps) { p = unsafe { *(p as *const usize) }; } // warm up
    let t = Instant::now();
    for _ in 0..steps { p = unsafe { *(p as *const usize) }; }
    let e = t.elapsed().as_nanos() as f64 / steps as f64;
    black_box(p);
    e
}

fn main() {
    let mut seed = 0x9E3779B97F4A7C15u64;
    println!("size_kib,latency_ns,add_ns,cycles");
    for kib in [4, 8, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 1024, 2048, 3072, 4096, 6144, 8192, 16384, 32768, 65536, 131072, 262144] {
        let (mut l, mut a) = (vec![], vec![]);
        for _ in 0..5 { a.push(add_ns()); l.push(chase_ns(kib * 1024, &mut seed)); a.push(add_ns()); }
        let (l, a) = (median(l), median(a));
        println!("{kib},{l:.3},{a:.4},{:.1}", l / a);
    }
    let n = 8192usize; // 8192 x 8192 32-bit integers = 256 MiB
    let m: Vec<u32> = (0..n * n).map(|i| i as u32 & 7).collect();
    let (mut r, mut c) = (vec![], vec![]);
    for _ in 0..5 {
        let t = Instant::now(); let mut s = 0u64;
        for i in 0..n { for j in 0..n { s += unsafe { m.as_ptr().add(i * n + j).read_volatile() } as u64; } }
        r.push(t.elapsed().as_secs_f64() * 1e3); let s1 = black_box(s);
        let t = Instant::now(); let mut s = 0u64;
        for j in 0..n { for i in 0..n { s += unsafe { m.as_ptr().add(i * n + j).read_volatile() } as u64; } }
        c.push(t.elapsed().as_secs_f64() * 1e3); assert_eq!(s1, black_box(s));
    }
    let (r, c) = (median(r), median(c));
    println!("matrix_rows_ms,{r:.0}\nmatrix_columns_ms,{c:.0}\nratio,{:.1}", c / r);
}
