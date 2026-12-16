// plan5 c10 (N1, Q-B <-> lookup_net_scoped, UP from an INTERFACE instance): the interface body reads `\a .b.x` upward (Q-B: the walk
// stops at the interface instance) ; top writes and reads through lookup_net_scoped.
interface ifc;
  initial #2 $display("c=%0d", \a+ .b.x);
endinterface
module top;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  ifc i ();
  initial begin \a+ .b.x = 5; #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  initial #10 $finish;
endmodule
