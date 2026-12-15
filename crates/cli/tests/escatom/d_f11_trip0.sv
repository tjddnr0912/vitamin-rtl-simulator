// EA1 round d, agy gem_diff2 F1-1 (b): a 0-trip generate-for labelled `gl` in mid (no element at all) ; an instance
// `gl` in top. `gl.x` in mid.
module sub; int x = 99; endmodule
module mid;
  for (genvar i = 0; i < 0; i++) begin : gl
    int x = i;
  end
  initial #1 $display("r=%0d", gl.x);
endmodule
module top;
  sub gl ();
  mid u ();
endmodule
