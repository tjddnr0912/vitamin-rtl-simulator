pub struct RtnKey(String);
impl RtnTable {
    pub fn get_unwalked(&self, spelling: &str) -> Option<u32> {
        let k = spelling.to_string();
        self.0.get(spelling)
    }
    pub fn idx(&self, spelling: &str) -> usize {
        spelling[..].len()
    }
    pub fn real(&self, u: &Use) -> usize {
        u.spelling().len() + Use::spelling(u).len() + format!("{}", u.spelling()).len()
    }
}
fn outer() {
    fn inner(x: u32) { walk_key_net(x); }
    self.walk_key_net(name);
    let f = |spelling: u32| spelling + 1;
    a.b.names.len();
}
fn outer() { dup(); }
