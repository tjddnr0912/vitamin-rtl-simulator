// r3 judge h1 = plan1 p05 verbatim body (order A: mid \a first).
module leaf #(parameter int V = 0); int x = V; endmodule
module mid; leaf #(1) b (); endmodule
module top;
  mid \a+  ();
  leaf #(2) \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .x);
endmodule
