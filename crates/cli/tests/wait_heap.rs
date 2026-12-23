//! `wait (expr)` over values that no net holds: queues, dynamic and associative arrays,
//! strings, and the properties of class objects (IEEE 1800-2017 9.4.3: the statements after
//! the `wait` "shall remain blocked until that condition becomes true before continuing").
//!
//! Oracles. verilator 5.052 (`--binary --timing`) prints the expected lines, except: it stops
//! at a null handle where the condition reads a property of an object that the same process
//! makes first (six of those cells were measured with `c != null && (<condition>)`, which
//! prints the same lines; the 70-bit property stops there too), it has no solver for
//! `randomize`, and it refuses the nonblocking write of an element. Those three cells follow
//! 9.4.3 alone. Icarus Verilog 13.0 agrees on strings and on the size and elements of a
//! dynamic array's `new`, `delete` and copy; it never wakes a `wait` for a write of one
//! element or for most changes of a queue, and stops at strings in an array.
//! Before the repair every `wait` here slept for good and the program ended with exit 0,
//! except where a net changed too (a class handle that takes another object, the result of
//! a pop), where the level was true on arrival, and where the call reads nets alone.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The lines `src` prints, the same on all three back ends, with exit 0.
fn prints(src: &str) -> Vec<String> {
    let mut first: Option<Vec<String>> = None;
    for backend in ["native", "interp", "vm"] {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("vita_wh_{}_{n}.sv", std::process::id()));
        std::fs::write(&path, src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .arg(&path)
            .args(["--backend", backend])
            .output()
            .expect("run vita");
        let _ = std::fs::remove_file(&path);
        assert!(
            out.status.success(),
            "{backend}\n{src}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| ["woke", "end", "A ", "B "].iter().any(|p| l.starts_with(p)))
            .map(str::to_string)
            .collect();
        match &first {
            None => first = Some(lines),
            Some(f) => assert_eq!(f, &lines, "{backend} differs from native\n{src}"),
        }
    }
    first.unwrap()
}

const CLASS: &str = "class C; int f = 1; bit [69:0] w = 0; rand int r;
  constraint k { r inside {[5:9]}; }
  function int get(); return f; endfunction
  function void put(int x); f = x; endfunction endclass";

/// `cond` is false at 1 when the `wait` arms, still false after `no` at 10, true after
/// `yes` at 20: the process resumes at 20. A declared object `c` is made first, by the
/// waiting process.
fn wakes_at_20(decl: &str, cond: &str, init: &str, no: &str, yes: &str) {
    let new = if decl.contains(" C c;") {
        "c = new;"
    } else {
        ""
    };
    let src = format!(
        "module top;\n  {decl}
  initial begin {new} #1 wait ({cond}); $display(\"woke %0t\", $time); end
  initial begin {init} #10 {no} #10 {yes} #10 $display(\"end\"); end\nendmodule\n"
    );
    assert_eq!(prints(&src), ["woke 20", "end"], "{src}");
}

#[test]
fn a_change_of_a_queue_wakes_the_wait() {
    let q = "int q[$] = '{3, 2}; int p[$] = '{1, 2, 3}; int d;";
    for (cond, no, yes) in [
        ("q.size() == 4", "q.push_back(1);", "q.push_back(5);"),
        ("q[0] == 5", "q.push_front(1);", "q.push_front(5);"),
        (
            "q.size() == 0",
            "void'(q.pop_front());",
            "void'(q.pop_back());",
        ),
        ("q.size() == 0", "q.delete(0);", "q.delete();"),
        ("q[1] == 7", "q.push_back(3);", "q.insert(1, 7);"),
        ("q[1] == 9", "q[1] = 4;", "q[1] = 9;"),
        ("q[1] == 9", "q[1] <= 4;", "q[1] <= 9;"),
        ("q[$] == 9", "q[1] = 4;", "q.push_back(9);"),
        ("q.sum() == 10", "q[1] = 4;", "q[0] = 6;"),
        ("q.size() == 3", "q[0] = 4;", "q = p;"),
        ("q[0] == 2", "q[0] = 4;", "q.sort();"),
    ] {
        wakes_at_20(q, cond, "", no, yes);
    }
    let s = "string q[$];";
    let cond = "q.size() > 0 && q[0] == \"go\"";
    wakes_at_20(s, cond, "", "q.push_back(\"no\");", "q[0] = \"go\";");
}

#[test]
fn a_change_of_a_dynamic_or_associative_array_wakes_the_wait() {
    let d = "int d[] = '{1, 2}; int e[] = '{3, 9}; int i = 0;";
    for (cond, no, yes) in [
        ("d.size() == 3", "d = new[1];", "d = new[3];"),
        ("d[1] == 9", "d[1] = 4;", "d[1] = 9;"),
        ("d[1] == 9", "d[1] = 4;", "d = e;"),
        ("d.size() == 0", "d[1] = 4;", "d.delete();"),
        (
            "d[i + 1][15:8] == 90",
            "d[1][7:0] = 90;",
            "d[1][15:8] = 90;",
        ),
    ] {
        wakes_at_20(d, cond, "", no, yes);
    }
    let r = "real d[] = '{1.0, 2.0};";
    wakes_at_20(r, "d[1] > 8.5", "", "d[1] = 4.25;", "d[1] = 9.5;");
    let a = "int a[int]; int k[string]; int v;";
    for (cond, no, yes) in [
        ("a.num() == 2", "a[5] = 1;", "a[6] = 1;"),
        ("a.exists(6) != 0", "a[5] = 1;", "a[6] = 1;"),
        (
            "a.num() == 0 && v",
            "begin a[5] = 1; v = 1; end",
            "a.delete(5);",
        ),
        ("k.exists(\"b\") != 0", "k[\"a\"] = 1;", "k[\"b\"] = 1;"),
    ] {
        wakes_at_20(a, cond, "", no, yes);
    }
}

#[test]
fn a_change_of_a_string_wakes_the_wait() {
    let s = "string s = \"abc\"; string t[2]; int n;";
    for (cond, no, yes) in [
        ("s == \"run\"", "s = \"stop\";", "s = \"run\";"),
        ("s.len() == 4", "s = \"ab\";", "s = {s, \"cd\"};"),
        ("s == \"xbc\"", "s.putc(1, \"b\");", "s.putc(0, \"x\");"),
        ("t[1] == \"go\"", "t[0] = \"go\";", "t[1] = \"go\";"),
        (
            "s == \"run\"",
            "n = $sscanf(\"walk 1\", \"%s\", s);",
            "n = $sscanf(\"run 1\", \"%s\", s);",
        ),
        (
            "s == \"v=7\"",
            "s = $sformatf(\"v=%0d\", 6);",
            "$sformat(s, \"v=%0d\", 7);",
        ),
    ] {
        wakes_at_20(s, cond, "", no, yes);
    }
}

/// Written through the handle the condition names, through another handle of the object, by
/// a method, by `randomize`, or the handle itself takes another object.
#[test]
fn a_change_of_an_object_wakes_the_wait() {
    let c = format!("{CLASS}\n  C c; C e; C n; int v;");
    for (cond, init, no, yes) in [
        ("c.f == 9", "", "c.f = 4;", "c.f = 9;"),
        ("c.w >> 69 != 0", "", "c.w = 4;", "c.w = {1'b1, 69'd0};"),
        ("c.f == 9", "e = c;", "e.f = 4;", "e.f = 9;"),
        ("c.f == 9", "", "c.put(4);", "c.put(9);"),
        ("c.f == 1", "c.f = 3;", "c.f = 4;", "c = new;"),
        ("c.r > 4", "", "c.r = 2;", "void'(c.randomize());"),
    ] {
        wakes_at_20(&c, cond, init, no, yes);
    }
    wakes_at_20(&c, "n != null", "", "v = 1;", "n = new;");
}

/// What a called routine reads. (Icarus refuses these; verilator
/// 5.052 wakes them.)
#[test]
fn what_a_called_routine_reads_wakes_the_wait() {
    let c = format!(
        "{CLASS}\n  C c; int q[$]; int d[] = '{{1, 2}};
  function automatic bit two(); return q.size() == 2; endfunction
  function automatic bit nine(); return c.f == 9; endfunction
  function automatic bit in1(int i); return d[i + 1] == 9; endfunction
  function automatic bit in0(int i); return in1(i); endfunction"
    );
    wakes_at_20(&c, "two()", "", "q.push_back(1);", "q.push_back(1);");
    wakes_at_20(&c, "nine()", "", "c.f = 4;", "c.f = 9;");
    wakes_at_20(&c, "in0(0)", "", "d[1] = 4;", "d[1] = 9;");
    wakes_at_20(&c, "c.get() == 9", "", "c.f = 4;", "c.f = 9;");
}

#[test]
fn the_wait_stands_in_a_fork_arm_or_a_task_and_reads_another_module() {
    let w = "$display(\"woke %0t\", $time);";
    for cond in ["q.size() == 2", "u.d[1] == 9", "u.s == \"go\""] {
        for (decl, body) in [
            (
                String::new(),
                format!("fork begin wait ({cond}); {w} end join"),
            ),
            (
                format!("task automatic t(input int k); wait ({cond}); {w} endtask"),
                "t(2);".to_string(),
            ),
            (
                format!("task t(input int k); wait ({cond}); {w} endtask"),
                "t(2);".to_string(),
            ),
        ] {
            let src = format!(
                "module sub; int d[] = '{{1, 2}}; string s; endmodule
module top; sub u(); int q[$];
  {decl}
  initial begin #1 {body} end
  initial begin #10 q.push_back(1); u.d[1] = 4; u.s = \"no\";
    #10 q.push_back(1); u.d[1] = 9; u.s = \"go\"; #10 $display(\"end\"); end
endmodule\n"
            );
            assert_eq!(prints(&src), ["woke 20", "end"], "{src}");
        }
    }
}

/// The reads of a routine a routine calls count too, and a call through an object may run an
/// override that reads what the declared method does not.
#[test]
fn what_an_inner_call_or_an_override_reads_wakes_the_wait() {
    let nested = "module top; int q[$];
  function automatic int g(); return q.size(); endfunction
  function automatic bit f(int k); return g() == k; endfunction
  initial begin wait (f(2)); $display(\"woke %0t\", $time); end
  initial begin #10 q.push_back(1); #10 q.push_back(2); #10 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(nested), ["woke 20", "end"]);
    let over = "module top;
  class B; int n; virtual function bit f(); return 0; endfunction endclass
  class E extends B; virtual function bit f(); return n == 3; endfunction endclass
  B c; E e;
  initial begin e = new; c = e; wait (c.f()); $display(\"woke %0t\", $time); end
  initial begin #20 e.n = 3; #10 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(over), ["woke 20", "end"]);
    let over = "module top; int d[] = '{1, 2};
  class B; virtual function int f(); return 0; endfunction endclass
  class E extends B; virtual function int f(); return top.d[1]; endfunction endclass
  B c; E e;
  initial begin e = new; c = e; wait (c.f() == 9); $display(\"woke %0t\", $time); end
  initial begin #20 d[1] = 9; #10 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(over), ["woke 20", "end"]);
}

/// A condition whose call reads a net alone is no such condition: it is asked when a net
/// changes and at no other time, not for the queue and the string that change beside it and
/// not a second time when the process runs. A string of the function's own frame is no
/// reason either. (Icarus prints these lines, and so did vita before; verilator asks at
/// every step.)
#[test]
fn a_call_that_reads_nets_alone_is_asked_as_before() {
    let src = "module top; int g = 0; int q[$]; string s;
  function automatic int f(int k); string t; t = \"x\"; if (t == \"x\") $display(\"A %0d\", k); return k; endfunction
  initial begin wait (f(g) == 3); $display(\"woke %0t\", $time); end
  initial begin #5 q.push_back(1); s = \"a\"; #5 g = 3; q.push_back(2); #5 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(src), ["A 0", "A 3", "woke 10", "end"]);
}

/// Two processes at one condition, and the first takes what both waited for: the second
/// waits on, for the next change. (Icarus runs the later process first and then never wakes
/// the other one on the queue; verilator prints these lines.)
#[test]
fn a_condition_that_is_false_again_keeps_its_process_waiting() {
    let q = "module top; int q[$]; int v, w;
  initial begin wait (q.size() > 0); v = q.pop_front(); $display(\"A %0d %0t\", v, $time); end
  initial begin wait (q.size() > 0); w = q.pop_front(); $display(\"B %0d %0t\", w, $time); end
  initial begin #10 q.push_back(5); #10 q.push_back(6); #10 $display(\"end %0d\", q.size()); end
endmodule\n";
    assert_eq!(prints(q), ["A 5 10", "B 6 20", "end 0"]);
    let c = "class C; int n = 0; endclass
module top; C c;
  initial begin c = new; wait (c.n > 0); c.n--; $display(\"A %0t\", $time); end
  initial begin #1 wait (c.n > 0); c.n--; $display(\"B %0t\", $time); end
  initial begin #10 c.n = 1; #10 c.n = 1; #10 $display(\"end %0d\", c.n); end
endmodule\n";
    assert_eq!(prints(c), ["A 10", "B 20", "end 0"]);
}

/// The level is tested first: a change made before the `wait` is reached is not missed, and
/// a level that rose and fell inside one body was never seen true.
#[test]
fn the_level_decides_not_the_change() {
    let src = "module top; int q[$]; int d; string s;
  initial begin #30 wait (q.size() > 0 && s == \"go\"); $display(\"woke %0t\", $time); end
  initial begin wait (q.size() > 1); $display(\"woke never\"); end
  initial begin #10 s = \"go\"; q.push_back(1); q.push_back(2); d = q.pop_back(); #30 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(src), ["woke 30", "end"]);
}

/// A method in the condition that counts its own calls writes a property at every
/// evaluation. That write is no reason to evaluate again: the run converges, and the change
/// that matters still wakes.
#[test]
fn what_the_condition_writes_itself_does_not_wake_it() {
    let src = "class C; int n; bit go; function bit f(); n = n + 1; return go; endfunction endclass
module top; C c; int k;
  initial begin c = new; wait (c.f()); $display(\"woke %0t\", $time); end
  initial begin #10 k = 1; #10 c.go = 1; #10 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(src), ["woke 20", "end"]);
    // Nothing else changes, so the count alone must not reach its bound. The simulators
    // split: Icarus prints `end` alone, verilator asks at every step and wakes at 2.
    let own = "class C; int n; function bit f(); n = n + 1; return n > 6; endfunction endclass
module top; C c;
  initial begin c = new; wait (c.f()); $display(\"woke %0t\", $time); end
  initial begin repeat (20) #1; $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(own), ["end"]);
}

/// The property is written while a continuous assignment is evaluated, and the assigned net
/// keeps its value: nothing but the property changed at that point of the time step.
#[test]
fn a_property_written_by_a_continuous_assignment_wakes_in_the_same_step() {
    let src = "class C; int n; function bit set(int a); n = a; return 0; endfunction endclass
module top; C c; int a; wire y;
  assign y = c.set(a);
  initial begin c = new; #1 wait (c.n == 5); $display(\"woke %0t\", $time); end
  initial begin #10 a = 4; #10 a = 5; #10 $display(\"end\"); end
endmodule\n";
    assert_eq!(prints(src), ["woke 20", "end"]);
}
