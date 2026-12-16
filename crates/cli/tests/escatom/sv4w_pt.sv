// agyverify4 F1-C write side: the WRITE goes through Q-B from top (deferred hier write), the READ inside g through lookup_net_scoped.
module top;
  if (1) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    initial #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x );
  end
  initial g.\a+ .b.x = 5;
endmodule
