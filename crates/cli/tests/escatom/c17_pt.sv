// plan5 c17 (N1, Q-B <-> lookup_net_scoped, UP then DOWN): a child instance inside singleton g2 reads `g.\a .b.x` (Q-B: up to top,
// then down through the sibling singleton g) ; g's body writes through lookup_net_scoped. PRE's hit = `top.g[0].\a.b.x`.
module child;
  initial #2 $display("c=%0d", g.\a+ .b.x);
endmodule
module top;
  if (1) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    initial begin \a+ .b.x = 5; #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  end
  if (1) begin : g2
    child c ();
  end
  initial #10 $finish;
endmodule
