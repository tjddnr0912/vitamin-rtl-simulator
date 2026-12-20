struct Row {
    name: String,
    width: u32,
}
impl Row {
    fn shapes(&self, rows: &[Row], key: &str) -> Vec<Row> {
        let first = rows[0].name.clone();
        let made = Row { name: first, width: self.width };
        let v = vec![Row { name: key.to_string(), width: 1 }];
        let n = format!("{} {}", rows[1].width, lookup(key));
        let w: Option<u32> = Some(width_of(&made));
        let _ = (n, w, v, Self::helper);
        rows.iter().map(|r| r.clone()).collect()
    }
}
#[inline]
#[cfg_attr(test, allow(dead_code))]
fn width_of(r: &Row) -> u32 {
    r.width
}
