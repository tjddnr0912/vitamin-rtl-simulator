fn pick(rows: &[u32], k: usize) -> Option<u32> { let r = rows.get(k)?; if *r > 4 { Some(*r) } else { None } }
