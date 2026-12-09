//! Sorting and deduplicating vertex and triangle ids, which every dab does several times over lists of tens of
//! thousands (the ring around the brush, the sphere queries, the leaves to refit). A least-significant-digit radix
//! sort on 11-bit digits is linear and makes no comparisons, which cost most in the browser engine; the result is the
//! same as `sort_unstable` followed by `dedup`.

const DIGIT: u32 = 11;
const BUCKETS: usize = 1 << DIGIT;

/// Sorts `ids` ascending and removes repeats.
pub fn sort_dedup(ids: &mut Vec<u32>) {
    if ids.len() < 1024 {
        ids.sort_unstable();
        ids.dedup();
        return;
    }
    let max = ids.iter().copied().max().unwrap_or(0);
    let mut src = std::mem::take(ids);
    let mut dst = vec![0u32; src.len()];
    let mut shift = 0;
    while shift < 32 && (max >> shift) != 0 {
        let mut start = [0usize; BUCKETS + 1];
        for &x in &src {
            start[((x >> shift) as usize & (BUCKETS - 1)) + 1] += 1;
        }
        for b in 0..BUCKETS {
            start[b + 1] += start[b];
        }
        for &x in &src {
            let b = (x >> shift) as usize & (BUCKETS - 1);
            dst[start[b]] = x;
            start[b] += 1;
        }
        std::mem::swap(&mut src, &mut dst);
        shift += DIGIT;
    }
    src.dedup();
    *ids = src;
}
