// plan5 c05 (N1, Q-B <-> lookup_net_scoped, DOWN through an INSTANCE then a SINGLETON): u's body writes through lookup_net_scoped ;
// top reads `u.g.\a .b.x` through Q-B. PRE's hit = `top.u.g[0].\a.b.x` (S + "." + joined = `top.u.g.\a.b.x` misses the `[0]`).
module m;
  if (1) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    initial begin \a+ .b.x = 5; #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  end
endmodule
module top;
  m u ();
  initial #2 $display("t=%0d", u.g.\a+ .b.x);
  initial #10 $finish;
endmodule
