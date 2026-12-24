//! Two processes at one `wait (expr)` over plain nets (IEEE 1800-2017 9.4.3: the statements
//! after the `wait` "shall remain blocked until that condition becomes true before
//! continuing"). One write wakes both; the first goes on and makes the condition false again
//! (takes the bus, takes the token), and the second, when its turn comes, has to find the
//! condition false and wait on. Before the repair it went on too: a bus lock let the whole
//! queue in, and a token was taken twice (a counter of tokens went to -2).
//!
//! Oracles. Icarus Verilog 13.0 and verilator 5.052 (`--binary --timing`) print the expected
//! lines on every cell below, except the last: where the condition calls a function,
//! verilator lets the whole queue in (the same condition written inline gives it the one
//! printed here), and Icarus agrees when the function takes the net as an argument.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The line `src` prints, the same on all three back ends, with exit 0.
fn prints(src: &str) -> String {
    let mut first: Option<String> = None;
    for backend in ["native", "interp", "vm"] {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("vita_wn_{}_{n}.sv", std::process::id()));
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
        let line = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| l.starts_with("r:"))
            .collect::<Vec<_>>()
            .join("\n");
        match &first {
            None => first = Some(line),
            Some(f) => assert_eq!(f, &line, "{backend} differs from native\n{src}"),
        }
    }
    first.unwrap()
}

/// `users` queue at one lock `busy` over `ty`; `free` holds when it is free, `take` and
/// `give` close and open it. `r:` is the most that were inside at once and how many got
/// through.
fn lock(ty: &str, free: &str, take: &str, give: &str, users: &str) -> String {
    let user = format!(
        "begin wait ({free}); {take} nin++; if (nin > worst) worst = nin; #3 nin--; {give} done++; end"
    );
    let users = users.replace('@', &user);
    prints(&format!(
        "module top; {ty} busy = 0; int nin = 0, worst = 0, done = 0;
  {users}
  initial begin #50 $display(\"r: worst=%0d done=%0d\", worst, done); $finish; end
endmodule\n"
    ))
}

const THREE: &str = "initial @ initial @ initial @";

#[test]
fn a_bus_lock_lets_one_in_whatever_the_net_is() {
    for (ty, free, take, give) in [
        ("bit", "!busy", "busy = 1;", "busy = 0;"),
        ("logic", "!busy", "busy = 1;", "busy = 0;"),
        ("int", "busy == 0", "busy = busy + 1;", "busy = busy - 1;"),
        ("byte", "!busy", "busy = 1;", "busy = 0;"),
        ("logic [7:0]", "busy == 8'd0", "busy = 8'hA5;", "busy = 0;"),
        (
            "bit [32:0]",
            "busy[32] == 0",
            "busy[32] = 1;",
            "busy[32] = 0;",
        ),
        (
            "logic [69:0]",
            "busy[69:60] == 0",
            "busy[65] = 1'b1;",
            "busy = '0;",
        ),
        (
            "bit signed [3:0]",
            "busy >= 0 && busy < 1",
            "busy = -1;",
            "busy = 0;",
        ),
        ("integer", "busy === 0", "busy = 1;", "busy = 0;"),
    ] {
        // the first arrives at 0 while it is free and goes in; the other two find it taken and
        // are woken together at 3, when it is given back: one of them goes in
        assert_eq!(
            lock(ty, free, take, give, THREE),
            "r: worst=1 done=3",
            "{ty}"
        );
    }
}

#[test]
fn a_task_in_a_fork_and_a_fork_arm_queue_at_the_lock_too() {
    let task = prints(
        "module top; bit busy = 0; int nin = 0, worst = 0;
  task automatic use_bus(); wait (!busy); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; endtask
  initial begin fork use_bus(); use_bus(); use_bus(); join $display(\"r: worst=%0d t=%0t\", worst, $time); end
endmodule\n",
    );
    assert_eq!(task, "r: worst=1 t=9");
    let arms = prints(
        "module top; bit busy = 0; int nin = 0, worst = 0;
  initial begin fork begin wait (!busy); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; end
    begin wait (!busy); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; end
    begin wait (!busy); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; end join
    $display(\"r: worst=%0d t=%0t\", worst, $time); end
endmodule\n",
    );
    assert_eq!(arms, "r: worst=1 t=9");
}

#[test]
fn a_token_is_taken_once() {
    let sem = |ty: &str, cond: &str, take: &str| {
        prints(&format!(
            "module top; {ty} n = 0; int got [3]; genvar g;
  for (g = 0; g < 3; g++) begin : c initial forever begin wait ({cond}); {take} got[g]++; #1; end end
  initial begin repeat (4) begin #5 n = n + 1; end #5 $display(\"r: n=%0d total=%0d\", n, got[0] + got[1] + got[2]); $finish; end
endmodule\n"
        ))
    };
    for (ty, cond, take) in [
        ("int", "n > 0", "n = n - 1;"),
        ("logic [7:0]", "n != 0", "n = n - 1;"),
        ("bit signed [7:0]", "n > 0", "n = n - 1;"),
        ("bit [69:0]", "n > 0", "n = n - 1;"),
        ("longint", "n > 0", "n--;"),
    ] {
        assert_eq!(sem(ty, cond, take), "r: n=0 total=4", "{ty}");
    }
}

#[test]
fn a_nonblocking_write_and_a_burst_wake_the_same() {
    // four tokens one at a time by a nonblocking write, three consumers
    let nba = prints(
        "module top; int n = 0; int total = 0;
  initial forever begin wait (n > 0); n = n - 1; total++; #1; end
  initial forever begin wait (n > 0); n = n - 1; total++; #1; end
  initial forever begin wait (n > 0); n = n - 1; total++; #1; end
  initial begin repeat (4) begin #5 n <= n + 1; end #5 $display(\"r: n=%0d total=%0d\", n, total); $finish; end
endmodule\n",
    );
    assert_eq!(nba, "r: n=0 total=4");
    // two tokens at once: both consumers go on, the third waits
    let two = prints(
        "module top; int n = 0; int total = 0;
  initial begin wait (n > 0); n--; total++; end
  initial begin wait (n > 0); n--; total++; end
  initial begin wait (n > 0); n--; total++; end
  initial begin #1 n = 2; #20 $display(\"r: n=%0d total=%0d\", n, total); $finish; end
endmodule\n",
    );
    assert_eq!(two, "r: n=0 total=2");
}

#[test]
fn another_module_reads_the_net_by_its_path() {
    let src = prints(
        "module kid(input int id); initial forever begin wait (top.n > 0); top.n = top.n - 1; top.got[id]++; #1; end endmodule
module top; int n = 0; int got [3];
  kid k0(0); kid k1(1); kid k2(2);
  initial begin repeat (4) #5 n = n + 1; #20 $display(\"r: n=%0d total=%0d\", n, got[0] + got[1] + got[2]); $finish; end
endmodule\n",
    );
    assert_eq!(src, "r: n=0 total=4");
}

#[test]
fn a_write_to_another_net_in_between_costs_nothing_and_a_free_wait_goes_on() {
    // the second process finds its condition still true after a write of an unrelated net
    let src = prints(
        "module top; int n = 0, other = 0, total = 0;
  initial begin wait (n > 0); other = 5; total++; end
  initial begin wait (n > 0); total++; end
  initial begin #1 n = 1; #20 $display(\"r: n=%0d other=%0d total=%0d\", n, other, total); $finish; end
endmodule\n",
    );
    assert_eq!(src, "r: n=1 other=5 total=2");
    // two consumers share six credits and none is taken twice
    let gnt = prints(
        "module top; logic [1:0] credit = 0; int a = 0, b = 0;
  initial repeat (3) begin wait (credit != 0) credit--; a++; #1; end
  initial repeat (3) begin wait (credit != 0) credit--; b++; #1; end
  initial begin repeat (6) #4 credit++; #4 $display(\"r: credit=%0d a+b=%0d\", credit, a + b); $finish; end
endmodule\n",
    );
    assert_eq!(gnt, "r: credit=0 a+b=6");
}

#[test]
fn a_condition_that_calls_a_function_asks_again_as_well() {
    // Icarus prints this line, verilator `worst=2`, and its own inline form of the condition
    // the line printed here.
    let src = prints(
        "module top; logic busy = 0; int nin = 0, worst = 0, done = 0;
  function automatic bit isfree(bit b); return !b; endfunction
  initial begin wait (isfree(busy)); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; done++; end
  initial begin wait (isfree(busy)); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; done++; end
  initial begin wait (isfree(busy)); busy = 1; nin++; if (nin > worst) worst = nin; #3 nin--; busy = 0; done++; end
  initial begin #50 $display(\"r: worst=%0d done=%0d\", worst, done); $finish; end
endmodule\n",
    );
    assert_eq!(src, "r: worst=1 done=3");
}
