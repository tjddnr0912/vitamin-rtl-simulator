// review2 probe: b1c_glx with the generate-for starting at 1 (no element 0): `gl` is still bound in mid
// (IEEE 1800-2017 27.4) ; rec_child_named detects the bound label by `<first>[0]` only.
module sub; int x = 99; endmodule
module mid;
  for (genvar i = 1; i < 3; i++) begin : gl
    int x = i;
  end
  initial #1 $display("r=%0d", gl.x);
endmodule
module top;
  sub gl ();
  mid u ();
endmodule
