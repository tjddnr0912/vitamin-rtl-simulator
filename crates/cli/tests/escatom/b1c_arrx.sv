// EA1 round c, agy F2-2 (a') with an instance array: `gl.x` in mid names mid's array `gl[0:1]` without an index ; an
// instance `gl` exists in top.
module sub; int x = 99; endmodule
module leaf; int x = 5; endmodule
module mid;
  leaf gl [0:1] ();
  initial #1 $display("r=%0d", gl.x);
endmodule
module top;
  sub gl ();
  mid u ();
endmodule
