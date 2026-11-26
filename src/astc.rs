pub fn batch_counts(total: usize, max_batch: usize) -> Vec<usize> {
    let cap = max_batch.max(1);
    let mut out = Vec::new();
    let mut rem = total;
    while rem > 0 {
        let n = rem.min(cap);
        out.push(n);
        rem -= n;
    }
    out
}
