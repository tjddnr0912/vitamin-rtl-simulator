// plan5 c04 (N1, Q-B <-> lookup_net_scoped, UP through a LOOP generate): a child instance in each iteration reads `\a .b.x` upward
// (Q-B ; its reader scope holds `[`, its atoms do not) ; the iteration body writes through lookup_net_scoped.
module child;
  initial #2 $display("c=%0d", \a+ .b.x);
endmodule
module top;
  for (genvar i = 0; i < 2; i++) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    child c ();
    initial \a+ .b.x = 5 + i;
  end
  initial #10 $finish;
endmodule
