// plan5 c07 (N1, Q-B <-> lookup_net_scoped, DOWN through an INSTANCE ARRAY element): each element writes through lookup_net_scoped ;
// top reads `u[1].\a .b.x` through Q-B (the atom `u[1]` holds `[` -> NOREC).
module m;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  initial begin \a+ .b.x = 5; #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
endmodule
module top;
  m u [0:1] ();
  initial #2 $display("t=%0d", u[1].\a+ .b.x);
  initial #10 $finish;
endmodule
