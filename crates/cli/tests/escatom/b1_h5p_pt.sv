// EA1 build, gem_prem9 F3-B12: h5 (premise3 h5_k7) with leafx's `x` initialised from a parameter, so lowering it walks
// out of `top.\a.b` (WalkStep) before the second producer of that text (`leafy \a.b`) is elaborated.
module leafx; localparam int V = 1; int x = V; endmodule
module leafy; int y = 2; endmodule
module mid; leafx b (); endmodule
module top;
  mid \a+  ();
  leafy \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .y);
endmodule
