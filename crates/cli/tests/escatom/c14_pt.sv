// plan5 c14 (N1, Q-B <-> the select-chain readers arrays.rs / hier.rs hier_sel_chain, DOWN through a singleton): an element write in g
// through lookup_net_scoped's select arm ; top's element read `g.\a .b.m[1]` deferred to Q-B (hier_sel).
module top;
  if (1) begin : g
    int \a+.b.m [0:1];
    if (1) begin : \a+ 
      if (1) begin : b
        int m [0:1];
      end
    end
    initial begin \a+ .b.m[1] = 5; #1 $display("g=%0d q=%0d", \a+ .b.m[1], \a+.b.m [1]); end
  end
  initial #2 $display("t=%0d", g.\a+ .b.m[1]);
  initial #10 $finish;
endmodule
