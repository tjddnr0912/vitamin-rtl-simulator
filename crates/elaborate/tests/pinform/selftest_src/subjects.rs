pub trait Walker {
    fn walk(&self) -> u32 {
        step()
    }
    fn name(&self) -> &str;
}
pub const NAMES: &[&str] = &["a", "b"];
pub static LIMIT: u32 = 3;
pub type Map = std::collections::BTreeMap<String, u32>;
pub union Bits {
    a: u32,
    b: f32,
}
macro_rules! twice {
    ($e:expr) => {
        $e + $e
    };
}
pub struct A;
pub struct B;
impl A {
    pub fn new() -> Self {
        make_a()
    }
}
impl B {
    pub fn new() -> Self {
        make_b()
    }
}
