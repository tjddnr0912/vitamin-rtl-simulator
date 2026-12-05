// EA1 round c, agy F2-2 (a'): `gl.x` in mid names mid's generate-for array without an index (refused) ; an instance
// `gl` exists one level up in top. The search must stop at mid (IEEE 1800-2017 27.4, 23.8).
module sub; int x = 99; endmodule
module mid;
  for (genvar i = 0; i < 2; i++) begin : gl
    int x = i;
  end
  initial #1 $display("r=%0d", gl.x);
endmodule
module top;
  sub gl ();
  mid u ();
endmodule
