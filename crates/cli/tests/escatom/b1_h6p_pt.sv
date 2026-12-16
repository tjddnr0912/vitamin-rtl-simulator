// EA1 build, gem_prem9 F3-B12: h5p with the two instantiations swapped (h6's order).
module leafx; localparam int V = 1; int x = V; endmodule
module leafy; int y = 2; endmodule
module mid; leafx b (); endmodule
module top;
  leafy \a+.b  ();
  mid \a+  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .y);
endmodule
