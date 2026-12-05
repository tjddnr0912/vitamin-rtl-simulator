// EA1 build, gem_prem9 F3-U04 (IndexedSingleton): `g[0].y` spells a singleton generate block by its storage index
// (IEEE 1800-2017 27.5 gives it none) ; `gl[1].x` indexes a generate-for array (legal).
module top;
  if (1) begin : g
    int y = 2;
  end
  for (genvar i = 0; i < 2; i++) begin : gl
    int x = i;
  end
  initial begin #1 $display("r=%0d %0d", g[0].y, gl[1].x); end
  initial #100 $finish;
endmodule
