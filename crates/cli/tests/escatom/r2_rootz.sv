// review2 probe: b1c_root with the second root declared AFTER top (root order vs the `root` flag).
module sub; initial #1 $display("k=%0d v=%0d", top.k, zz.v); endmodule
module top;
  int k = 3;
  sub u ();
endmodule
module zz; int v = 7; endmodule
