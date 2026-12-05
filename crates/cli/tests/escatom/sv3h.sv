// agyverify4 F1-B2 cross-table, observable through Q-D's frames_reserve gate (frames_reserve.rs:703-723): in m, a module TASK `\g[0$f`
// (Bound, task_table) and an automatic FUNCTION f in generate block `\g[0.$x` (Gen, func_table, key `\g[0$f`). From top, the
// expression `u.\g[0$f (1)` names m's TASK `\g[0$f` (IEEE 23.6) : a task in an expression is illegal (13.4, 13.3).
module m;
  task automatic \g[0$f (output int y); y = 7; endtask
  if (1) begin : \g[0.$x 
    function automatic int f(int k); return k + 40; endfunction
    initial #1 $display("in=%0d", f(1));
  end
endmodule
module top;
  m u ();
  initial #2 $display("h=%0d", u.\g[0$f (1));
endmodule
