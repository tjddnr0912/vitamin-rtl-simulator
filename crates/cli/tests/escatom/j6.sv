// premise2 j6: a plain scope argument `$dumpvars(0, sub)` issued INSIDE an instance named `\u ` ; a net z of top lies outside.
// The const's fq candidate is show_miss("sub") under the current scope `top.\u` (systask.rs:685).
module m;
  if (1) begin : sub
    int y = 2;
  end
  initial begin $dumpfile("w.vcd"); $dumpvars(0, sub); end
endmodule
module top;
  int z = 7;
  m \u  ();
  initial #1 $display("y=%0d z=%0d", \u .sub.y, z);
endmodule
