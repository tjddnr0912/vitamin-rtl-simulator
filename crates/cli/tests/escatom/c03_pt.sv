// plan5 c03 (N1, Q-B <-> lookup_net_scoped, DOWN through a LOOP generate g[i]): each iteration writes and reads through
// lookup_net_scoped ; top reads `g[1].\a .b.x` through Q-B (the atom `g[1]` holds `[` -> NOREC on the record side).
module top;
  for (genvar i = 0; i < 2; i++) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    initial begin \a+ .b.x = 5 + i; #1 $display("g%0d=%0d q=%0d", i, \a+ .b.x, \a+.b.x ); end
  end
  initial #2 $display("t=%0d", g[1].\a+ .b.x);
  initial #10 $finish;
endmodule
