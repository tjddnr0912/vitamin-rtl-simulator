// EA1 build, gem_prem9 F3-U04 (WalkAbove): a generate-for label read without an index from inside another generate
// block — gen_spelling_hint walks outward from `top.h[0]` (scoped_key_at_or_above) to find `gl` at `top`.
module top;
  for (genvar i = 0; i < 2; i++) begin : gl
    int x = i;
  end
  if (1) begin : h
    initial #1 $display("r=%0d", gl.x);
  end
  initial #100 $finish;
endmodule
