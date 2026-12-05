// agyverify4 F1-C discriminator: sv4 without the write. Which object does PRE's Q-B read `g.\a .b.x` from top reach?
// escaped net `\a.b.x` in g = 3 ; generate g -> \a -> b -> x = 1 (IEEE 23.6 / 27.5: the path names the generate's x).
module top;
  if (1) begin : g
    int \a.b.x = 3;
    if (1) begin : \a 
      if (1) begin : b
        int x = 1;
      end
    end
  end
  initial #2 $display("t=%0d", g.\a .b.x);
endmodule
