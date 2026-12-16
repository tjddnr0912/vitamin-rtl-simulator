// two distinct objects whose flat dotted texts are equal: instance \a -> b -> x and instance \a.b -> x (IEEE 23.6 unique path names)
module leaf #(parameter int V = 0); int x = V; endmodule
module mid; leaf #(1) b (); endmodule
module top;
  mid \a+  ();
  leaf #(2) \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .x);
endmodule
