// b9-nb-plan1 U1 cell n1_nest: the children of two colliding parents (IEEE 1800-2017 23.6: `\a .b` and `\a.b ` are two
// objects with one text) each hold a named generate block `g` -- a child collision the parent-text compare cannot see.
module leaf #(parameter int V = 0); int x = V; if (1) begin : g int y = V + 10; end endmodule
module mid; leaf #(1) b (); endmodule
module top;
  mid \a+  ();
  leaf #(2) \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.g.y, \a+.b .g.y);
endmodule
