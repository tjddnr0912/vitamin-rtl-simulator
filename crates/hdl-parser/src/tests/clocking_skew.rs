use super::*;

// AGY-F1 / F-ESC: `1step` is ONE terminal of `delay_value` (IEEE 1800-2017
// A.2.2.3), lexed as `IntDecimal("1")` + `Word(Ident("step"))`. The parser
// decides the pair on `text_at`'s source spelling, which keeps the `\` of an
// escaped identifier (5.6.1: `\step ` is the identifier `step`), so an escape
// leaves the skew `#1` followed by the name `step`; the four `*escaped*` tests
// below pin that `\`. A space between them (`#1 step`) is still read as
// `#1step` (pre-existing ; R9-21 dropped F-1STEP's span test, filed as
// Q-CLKSKEW). Oracle: verilator 5.054 refuses `input #1\step sig;` (`syntax
// error, unexpected IDENTIFIER, expecting ',' or ';'`), runs `input #1step sig;`
// and `input #1 \step ;` (a skew `#1` on the signal `step`) ; iverilog 13.0 has
// no clocking blocks (W/batch9/lens-diff/agy/clk).

/// Each clocking item's `(name, skew_raw)`.
type Items = Vec<(String, Option<String>)>;
/// A parse error as `(expected, found text)`.
type Err1 = Option<(String, String)>;

/// Parse `<items>` inside a clocking block; return the items and the first
/// parse error.
fn clk_items(items: &str) -> (Items, Err1) {
    let src = format!(
        "module m;\nlogic clk, sig, step;\nclocking cb @(posedge clk);\n{items}\nendclocking\nendmodule"
    );
    let (su, errs) = p(&src);
    let su = su.expect("a source unit");
    let m = first_module(&su);
    let Some(ModuleItem::Clocking(cd)) =
        m.body.iter().find(|i| matches!(i, ModuleItem::Clocking(_)))
    else {
        panic!("no clocking block in {src}");
    };
    let got = cd
        .items
        .iter()
        .map(|it| (it.name.name.to_string(), it.skew_raw.clone()))
        .collect();
    let first = errs.first().map(|e| {
        let (lo, hi) = (e.found_span.lo as usize, e.found_span.hi as usize);
        (e.expected.to_string(), src[lo..hi].to_string())
    });
    (got, first)
}

/// `sig` stands where the item's `;` belongs.
fn semi_expected_at_sig() -> Err1 {
    Some(("';' after a clocking item".to_string(), "sig".to_string()))
}

fn one(name: &str, skew: &str) -> Items {
    vec![(name.to_string(), Some(skew.to_string()))]
}

#[test]
fn clocking_input_1step_adjacent_is_1step() {
    let (items, errs) = clk_items("input #1step sig;");
    assert_eq!(errs, None);
    assert_eq!(items, one("sig", "#1step"));
}

#[test]
fn clocking_input_1_escaped_step_is_not_1step() {
    // Pins F-ESC's `\` on the skew: `text_at` reads `\step`, never `step`.
    // `#1\step sig;` = `#1`, the name `step`, then `sig` where `;` belongs.
    let (items, errs) = clk_items("input #1\\step sig;");
    assert_eq!(items, one("step", "#1"));
    assert_eq!(errs, semi_expected_at_sig());
}

#[test]
fn clocking_input_1_space_escaped_step_is_skew_on_step() {
    // Pins F-ESC's `\` on the skew: `text_at` reads `\step`, never `step`.
    // Legal: the skew `#1` on the signal `step`.
    let (items, errs) = clk_items("input #1 \\step ;");
    assert_eq!(errs, None);
    assert_eq!(items, one("step", "#1"));
}

#[test]
fn clocking_default_1step_adjacent_is_1step() {
    let (items, errs) = clk_items("default input #1step;\ninput sig;");
    assert_eq!(errs, None);
    assert_eq!(items, one("sig", "#1step"));
}

#[test]
fn clocking_default_1_escaped_step_is_not_1step() {
    // Pins F-ESC's `\` on the skew: `text_at` reads `\step`, never `step`.
    let (items, _errs) = clk_items("default input #1\\step ;\ninput sig;");
    assert_eq!(items, one("sig", "#1"));
}

#[test]
fn clocking_default_1_space_escaped_step_is_not_1step() {
    // Pins F-ESC's `\` on the skew: `text_at` reads `\step`, never `step`.
    let (items, _errs) = clk_items("default input #1 \\step ;\ninput sig;");
    assert_eq!(items, one("sig", "#1"));
}
