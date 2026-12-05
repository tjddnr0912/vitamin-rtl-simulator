// EA1 build, gem_prem9 F3-B13, the other producer order (instance array first).
module m; int x = 1; endmodule
module top;
  m g[0:0] ();
  if (1) begin : g
    int y = 2;
  end
  initial begin #1 $display("r=%0d", g.y); end
  initial #100 $finish;
endmodule
