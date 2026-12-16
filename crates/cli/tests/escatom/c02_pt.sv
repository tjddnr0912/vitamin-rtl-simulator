// plan5 c02 (N1, Q-B <-> lookup_net_scoped, UP through a singleton): a child instance inside singleton g reads `\a .b.x` upward (Q-B:
// lookup_net_scoped stops at the instance) ; top writes and reads through lookup_net_scoped (exact hit on the escaped net).
module child;
  initial #2 $display("c=%0d", \a+ .b.x);
endmodule
module top;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  if (1) begin : g
    child c ();
  end
  initial begin \a+ .b.x = 5; #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  initial #10 $finish;
endmodule
