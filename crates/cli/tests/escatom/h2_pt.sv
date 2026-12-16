// r3 judge h2 = p05 with the two instantiations swapped (H-ORDER's other order).
module leaf #(parameter int V = 0); int x = V; endmodule
module mid; leaf #(1) b (); endmodule
module top;
  leaf #(2) \a+.b  ();
  mid \a+  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .x);
endmodule
