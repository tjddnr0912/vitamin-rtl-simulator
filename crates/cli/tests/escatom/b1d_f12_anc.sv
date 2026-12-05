// EA1 round d, agy gem_diff2 F1-2: `if (1) begin : g` (stored `top.g[0]`) and `leaf g [0:0]` (element `top.g[0]`) collide
// on one scope text, so the node is ambiguous ; leaf's `gl[1].x` asks IndexedSingleton about a key under that node.
module leaf;
  for (genvar i = 0; i < 2; i++) begin : gl
    int x = i;
  end
  initial #1 $display("%0d", gl[1].x);
endmodule
module top;
  if (1) begin : g
    int y = 1;
  end
  leaf g [0:0] ();
endmodule
