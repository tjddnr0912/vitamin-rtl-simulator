// EA1 round c, plain control for agy F2-2 (b)'s fix: absolute names from a child (`top.k`) and into a second root
// (`a.v`, module a instantiated by no one) commit to root instances.
module a; int v = 7; endmodule
module sub; initial #1 $display("k=%0d v=%0d", top.k, a.v); endmodule
module top;
  int k = 3;
  sub u ();
endmodule
