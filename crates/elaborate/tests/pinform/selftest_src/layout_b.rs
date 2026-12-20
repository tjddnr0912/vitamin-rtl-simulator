fn before() {}

fn pick(rows: &[u32], k: usize) -> Option<u32> {
    // a comment is no syntax
    let r = rows.get(k)?;
    if *r > 3 {
        Some(*r)
    } else {
        None
    }
}
