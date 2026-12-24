//! Q-NAMERES S1: every identifier gets an occurrence id at elaborate's run entry, a binder
//! records what each module-instantiation name means, and the five instantiation reads go
//! through that record (toplevel.rs `collect_instantiated` ; instance.rs
//! `elaborate_child_instances_inner`'s interface flatten, module pick and interface
//! fallback ; net_util.rs `declare_implicit_nets`' interface set). No output moves ; these
//! pins hold the PRE output of each read's shapes (PRE = vita c6115da5, the binary before
//! S1 ; the oracles are named per cell) so a record that answers otherwise is red.
//!
//! - P-DEF module first-wins (IEEE 1800-2017 §3.13 (a): two modules of one name "shall not"
//!   — vita reports E2001 and goes on with the FIRST, which is `build_module_map`'s rule):
//!   `d2` (the first copy holds an implicit net: W2003 printed) and its twin `d1` (the
//!   second copy holds it: no W2003) tell the first from the last ; `dupb` adds a `bind`
//!   naming the duplicated module (a record off by one module instantiates `t` inside `m`:
//!   "recursive module instantiation"). iverilog 13.0 refuses d2 ("'m' has already been
//!   declared in this scope", rc=2) ; verilator 5.054 runs it ("R m=first").
//! - P-IFACE one cell per interface read: `vif_bind` (the early interface flatten,
//!   instance.rs: a virtual interface bound to an interface instance), `ifn` (the interface
//!   fallback after the module pick, and the implicit-net filter of an interface instance
//!   passed as a port actual), `iface_two` (net_util.rs's interface set: `sub s1(u1)` must
//!   not declare an implicit net `top.u1`). verilator 5.054 agrees on `ifn` ("R d=9").
//! - P-COUNT the walk is total over a parsed population: for every lexable, parsable
//!   `crates/testdata/cells/**/*.sv`, `number_walk`'s count equals the count of `Ident`
//!   structs serde serializes (a counting `Serializer` below), and the ids it gives are
//!   `0..n`. A holder type that lost its `UseWalk` derive is skipped silently by the walk's
//!   autoref dispatch, so this (with hdl-ast's U3 coverage pin) is what sees it.
use hdl_ast::number::{number_walk, UseWalk};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Run `vita t.sv` in a fresh directory ; stdout + stderr lines and the exit code.
fn run(src: &str) -> (Vec<String>, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vita_nrs1_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&dir)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&dir);
    let s =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let mut v: Vec<String> = s.lines().map(|l| l.trim_end().to_string()).collect();
    v.sort();
    (v, out.status.code().unwrap_or(-1))
}

fn pin(src: &str, want: &[&str], rc: i32) {
    let (got, code) = run(src);
    let mut w: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    w.sort();
    assert_eq!((got, code), (w, rc), "{src}");
}

const TS: &str = "warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base";
const DUP_M: &str = "error[VITA-E2001] E-DUP-UNIT: module `m` declared 2 times";

const D2: &str = "module m(input logic c);
  assign zz_undeclared = c;
  initial #1 $display(\"R m=first\");
endmodule
module m(input logic c);
  initial #1 $display(\"R m=second\");
endmodule
module t;
  logic c = 1'b1;
  m u(.c(c));
  initial #10 $finish;
endmodule
";

const D1: &str = "module m(input logic c);
  initial #1 $display(\"R m=first\");
endmodule
module m(input logic c);
  assign zz_undeclared = c;
  initial #1 $display(\"R m=second\");
endmodule
module t;
  logic c = 1'b1;
  m u(.c(c));
  initial #10 $finish;
endmodule
";

const DUPB: &str = "module m(input logic c);
  initial #1 $display(\"R m=first\");
endmodule
module m(input logic c);
  initial #1 $display(\"R m=second\");
endmodule
module chk(input logic c);
  initial #2 $display(\"R chk c=%0d\", c);
endmodule
module t;
  logic c = 1'b1;
  m u(.c(c));
  initial #10 $finish;
endmodule
bind m chk b(.c(c));
";

/// The FIRST `m` is elaborated: its implicit net is reported. PRE: E2001 + W2003, rc=1.
#[test]
fn p_def_d2_first_copy_wins() {
    pin(
        D2,
        &[
            TS,
            DUP_M,
            "t.sv:10:5: warning[VITA-W2003] W-PARSE-IMPLICIT-NET: implicit net `t.u.zz_undeclared` inferred as a 1-bit wire (IEEE 1364-2005 §3.5); declare it explicitly, or use ``default_nettype none`` to make this an error [in t.u]",
            "errors=1 warnings=2 notes=0",
        ],
        1,
    );
}

/// The twin: the implicit net sits in the SECOND copy, which is not elaborated. PRE: E2001
/// only, rc=1.
#[test]
fn p_def_d1_second_copy_unread() {
    pin(D1, &[TS, DUP_M, "errors=1 warnings=1 notes=0"], 1);
}

/// A `bind` naming the duplicated module. PRE: E2001 only, rc=1.
#[test]
fn p_def_dupb_bind_names_the_duplicate() {
    pin(DUPB, &[TS, DUP_M, "errors=1 warnings=1 notes=0"], 1);
}

/// instance.rs's early interface flatten. PRE: `9`, rc=0.
#[test]
fn p_iface_vif_bind() {
    pin(
        "interface ifc; logic [3:0] d = 4'h9; endinterface
module top;
  ifc u();
  virtual ifc v;
  initial begin v = u; #1 $display(\"%h\", v.d); end
endmodule
",
        &[
            TS,
            "9",
            "simulation ended (Quiescent) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// The interface fallback after the module pick, and an interface instance as a port
/// actual. PRE: `R d=9`, rc=0 (verilator 5.054 `R d=9` ; iverilog 13.0 refuses the
/// interface port: "syntax error").
#[test]
fn p_iface_ifn() {
    pin(
        "interface simple_if; logic [3:0] d; endinterface
module child(simple_if s);
  initial #1 $display(\"R d=%0d\", s.d);
endmodule
module t;
  simple_if bus();
  assign bus.d = 4'd9;
  child c(bus);
  initial #5 $finish;
endmodule
",
        &[
            TS,
            "R d=9",
            "simulation ended (Finish) at time 5",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// net_util.rs's interface set: `sub s1(u1)` declares no implicit net. PRE: six lines, rc=0.
#[test]
fn p_iface_iface_two() {
    pin(
        "package pk; function automatic int stat(input int a); return a + 1; endfunction endpackage
interface ifc #(parameter W = 1); logic [W-1:0] d; int r; initial begin r = pk::stat(W); $display(\"%m r=%0d\", r); end endinterface
module sub(ifc p); initial #1 $display(\"%m %0d\", $bits(p.d)); endmodule
module top; ifc #(1) u1(); ifc #(2) u2(); sub s1(u1); sub s2(u2);
  for (genvar i = 0; i < 2; i++) begin : g ifc #(3) i3(); end
endmodule
",
        &[
            TS,
            "top.u1 r=2",
            "top.u2 r=3",
            "top.g[0].i3 r=4",
            "top.g[1].i3 r=4",
            "top.s1 1",
            "top.s2 2",
            "simulation ended (Quiescent) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

// ---------------------------------------------------------------------------------------
// P-COUNT

mod count {
    use serde::ser::{self, Serialize};

    /// Counts the `Ident` structs serde serializes (every other value is walked and dropped).
    #[derive(Default)]
    pub struct Count {
        pub idents: u64,
    }

    #[derive(Debug)]
    pub struct E(String);
    impl std::fmt::Display for E {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(&self.0)
        }
    }
    impl std::error::Error for E {}
    impl ser::Error for E {
        fn custom<T: std::fmt::Display>(m: T) -> Self {
            E(m.to_string())
        }
    }

    macro_rules! leaf {
        ($($f:ident: $t:ty),*) => { $( fn $f(self, _: $t) -> Result<(), E> { Ok(()) } )* };
    }

    impl ser::Serializer for &mut Count {
        type Ok = ();
        type Error = E;
        type SerializeSeq = Self;
        type SerializeTuple = Self;
        type SerializeTupleStruct = Self;
        type SerializeTupleVariant = Self;
        type SerializeMap = Self;
        type SerializeStruct = Self;
        type SerializeStructVariant = Self;
        leaf!(serialize_bool: bool, serialize_i8: i8, serialize_i16: i16, serialize_i32: i32,
              serialize_i64: i64, serialize_u8: u8, serialize_u16: u16, serialize_u32: u32,
              serialize_u64: u64, serialize_f32: f32, serialize_f64: f64, serialize_char: char,
              serialize_str: &str, serialize_bytes: &[u8]);
        fn serialize_none(self) -> Result<(), E> {
            Ok(())
        }
        fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), E> {
            v.serialize(self)
        }
        fn serialize_unit(self) -> Result<(), E> {
            Ok(())
        }
        fn serialize_unit_struct(self, _: &'static str) -> Result<(), E> {
            Ok(())
        }
        fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), E> {
            Ok(())
        }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _: &'static str,
            v: &T,
        ) -> Result<(), E> {
            v.serialize(self)
        }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            v: &T,
        ) -> Result<(), E> {
            v.serialize(self)
        }
        fn serialize_seq(self, _: Option<usize>) -> Result<Self, E> {
            Ok(self)
        }
        fn serialize_tuple(self, _: usize) -> Result<Self, E> {
            Ok(self)
        }
        fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, E> {
            Ok(self)
        }
        fn serialize_tuple_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self, E> {
            Ok(self)
        }
        fn serialize_map(self, _: Option<usize>) -> Result<Self, E> {
            Ok(self)
        }
        fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, E> {
            if name == "Ident" {
                self.idents += 1;
            }
            Ok(self)
        }
        fn serialize_struct_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self, E> {
            Ok(self)
        }
    }

    macro_rules! compound {
        ($tr:ident, $f:ident) => {
            impl ser::$tr for &mut Count {
                type Ok = ();
                type Error = E;
                fn $f<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), E> {
                    v.serialize(&mut **self)
                }
                fn end(self) -> Result<(), E> {
                    Ok(())
                }
            }
        };
    }
    compound!(SerializeSeq, serialize_element);
    compound!(SerializeTuple, serialize_element);
    compound!(SerializeTupleStruct, serialize_field);
    compound!(SerializeTupleVariant, serialize_field);

    impl ser::SerializeMap for &mut Count {
        type Ok = ();
        type Error = E;
        fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), E> {
            k.serialize(&mut **self)
        }
        fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), E> {
            v.serialize(&mut **self)
        }
        fn end(self) -> Result<(), E> {
            Ok(())
        }
    }
    impl ser::SerializeStruct for &mut Count {
        type Ok = ();
        type Error = E;
        fn serialize_field<T: ?Sized + Serialize>(
            &mut self,
            _: &'static str,
            v: &T,
        ) -> Result<(), E> {
            v.serialize(&mut **self)
        }
        fn end(self) -> Result<(), E> {
            Ok(())
        }
    }
    impl ser::SerializeStructVariant for &mut Count {
        type Ok = ();
        type Error = E;
        fn serialize_field<T: ?Sized + Serialize>(
            &mut self,
            _: &'static str,
            v: &T,
        ) -> Result<(), E> {
            v.serialize(&mut **self)
        }
        fn end(self) -> Result<(), E> {
            Ok(())
        }
    }

    pub fn idents<T: Serialize>(v: &T) -> u64 {
        let mut c = Count::default();
        v.serialize(&mut c).expect("count");
        c.idents
    }
}

fn sv_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut es: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    es.sort();
    for p in es {
        if p.is_dir() {
            sv_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "sv") {
            out.push(p);
        }
    }
}

/// (files checked, Idents numbered, mismatches) over every lexable, parsable cell.
fn population() -> (u64, u64, Vec<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/cells");
    let mut files = Vec::new();
    sv_files(&root, &mut files);
    let (mut checked, mut total, mut bad) = (0u64, 0u64, Vec::new());
    for f in &files {
        let Ok(src) = std::fs::read_to_string(f) else {
            continue;
        };
        let (toks, le) = hdl_lexer::lex(&src);
        if !le.is_empty() {
            continue;
        }
        let (Some(mut su), pe) = hdl_parser::parse(&toks, &src) else {
            continue;
        };
        if !pe.is_empty() {
            continue;
        }
        let serde_n = count::idents(&su);
        let n = number_walk(&mut su).uses;
        let mut ids = Vec::new();
        su.walk_ids(&mut |i: &mut hdl_ast::Ident| ids.push(i.id.0));
        let dense = ids.iter().copied().eq(0..n);
        if u64::from(n) != serde_n || !dense {
            bad.push(format!(
                "{}: walk {n} serde {serde_n} dense {dense}",
                f.display()
            ));
        }
        checked += 1;
        total += u64::from(n);
    }
    (checked, total, bad)
}

#[test]
fn p_count_walk_equals_serde_over_the_cells() {
    // the parser, serde and the walk recurse per nesting level: run on a big stack, as `vita`
    // runs its front end (a debug test thread's default stack overflows on the depth cells)
    let (checked, total, bad) = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(population)
        .expect("spawn")
        .join()
        .expect("population");
    eprintln!(
        "P-COUNT checked={checked} idents={total} mismatches={}",
        bad.len()
    );
    assert!(bad.is_empty(), "{bad:#?}");
    // an observation, not 0 hits: at Q-NAMERES S1 the cell tree held 8969 .sv files, of
    // which 5541 lex and parse standalone, holding 180375 identifiers (the tree only grows)
    assert!(checked >= 5541, "only {checked} cells lexed and parsed");
    assert!(total >= 180_375, "only {total} identifiers numbered");
}
