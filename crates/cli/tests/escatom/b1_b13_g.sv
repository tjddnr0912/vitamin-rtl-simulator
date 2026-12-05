// EA1 build, gem_prem9 F3-B13: a singleton generate block `g` (stored `g[0]`) and a one-element instance array `g[0:0]`
// (element `g[0]`) in one scope: the same text `top.g[0]`, the same segment record (label g, index 0), two scope kinds.
module m; int x = 1; endmodule
module top;
  if (1) begin : g
    int y = 2;
  end
  m g[0:0] ();
  initial begin #1 $display("r=%0d", g.y); end
  initial #100 $finish;
endmodule
