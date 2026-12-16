// S-NB M5 cell: h1's collision (`mid \a` child `b` + `leaf \a.b`, both text `top.\a.b`) where leaf holds a
// block-local initializer, so its `$blk$` scope text is held by two objects when the flush re-enters it.
module leaf #(parameter int V = 0);
  int x, z;
  initial begin
    int y = V + 10;
    x = y;
  end
  initial begin
    int y = V + 20;
    z = y;
  end
endmodule
module mid; leaf #(1) b (); endmodule
module top;
  mid \a+  ();
  leaf #(2) \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .x);
endmodule
