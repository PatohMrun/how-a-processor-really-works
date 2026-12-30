// Is the row/column gap an artefact of a power-of-two grid? Same loops as latency.rs, several widths.
// Build: rustc -O matrix.rs
use std::hint::black_box;
use std::time::Instant;
fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] }
fn main() {
    println!("n,rows_ms,columns_ms,ratio");
    for n in [7000usize, 8000, 8191, 8192, 8193, 8200, 9000, 10000] {
        let m: Vec<u32> = (0..n * n).map(|i| i as u32 & 7).collect();
        let (mut r, mut c) = (vec![], vec![]);
        for _ in 0..7 {
            let t = Instant::now(); let mut s = 0u64;
            for i in 0..n { for j in 0..n { s += unsafe { m.as_ptr().add(i * n + j).read_volatile() } as u64; } }
            r.push(t.elapsed().as_secs_f64() * 1e3); let s1 = black_box(s);
            let t = Instant::now(); let mut s = 0u64;
            for j in 0..n { for i in 0..n { s += unsafe { m.as_ptr().add(i * n + j).read_volatile() } as u64; } }
            c.push(t.elapsed().as_secs_f64() * 1e3); assert_eq!(s1, black_box(s));
        }
        let (r, c) = (median(r), median(c));
        println!("{n},{r:.1},{c:.0},{:.1}", c / r);
    }
}
