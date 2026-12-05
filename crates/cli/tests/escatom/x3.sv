// r3 judge x3: a cross-instance indexed read into an escaped instance array whose name holds `.` — the parser mints ONE atom
// `\a.b[1]` (lvalue.rs:28), the read is deferred (expr_main.rs:396-428) to hier_resolve = funnel Q-B, whose record side has no record
// for a parser mint.
module m; int x = 7; endmodule
module top;
  m \a.b [0:1] ();
  initial begin #1 $display("r=%0d", \a.b [1].x); end
  initial #100 $finish;
endmodule
