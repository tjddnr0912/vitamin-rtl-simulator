// plan4 p07L (M3/M5): p07 with the second object an INSTANCE `\a.b` (net text `top.\a.b.x`, the read's joined text exactly) instead of a generate block.
// Which route answers (lookup_net_scoped or Q-B) is not measured here: CC-B keeps PRE either way (an exact text hit).
module leaf; int x = 2; endmodule
module top;
  if (1) begin : \a 
    if (1) begin : b
      int x = 1;
    end
  end
  leaf \a.b  ();
  initial #1 $display("p=%0d q=%0d", \a .b.x, \a.b .x);
  initial #100 $finish;
endmodule
