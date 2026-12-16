// plan5 c01 (N1, pair Q-B <-> lookup_net_scoped, DOWN through TWO singletons g -> h): the write and two reads in h are lookup_net_scoped
// (an exact text hit on the escaped net `\a.b.x`) ; top's read `g.h.\a .b.x` is deferred to Q-B. PRE's Q-B hit = `top.g[0].h[0].\a.b.x`.
module top;
  if (1) begin : g
    if (1) begin : h
      int \a+.b.x = 3;
      if (1) begin : \a+ 
        if (1) begin : b
          int x = 1;
        end
      end
      initial begin \a+ .b.x = 5; #1 $display("h=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
    end
  end
  initial #2 $display("t=%0d", g.h.\a+ .b.x);
  initial #10 $finish;
endmodule
