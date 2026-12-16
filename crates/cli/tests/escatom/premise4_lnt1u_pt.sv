// plan4 lnt1u (M5 NB3-4): lnt1 + a WRITE through the path in top and an UPWARD read from a child (route B, Q-B). PRE resolves all three to
// the net `\a.b.x` ; the child's line is right on PRE by accident. If Q-B alone moved to the record (the generate's x) the child would
// read 1: right -> wrong. CC-B (an exact text hit keeps PRE on Q-B) is the rule this cell guards.
module child;
  initial #2 $display("c=%0d", top.\a+ .b.x);
endmodule
module top;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  child u ();
  initial begin \a+ .b.x = 5; #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  initial #100 $finish;
endmodule
