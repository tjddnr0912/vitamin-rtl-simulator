// agyverify4 F1-C control: sv4 with an INSTANCE `u` in place of the singleton generate `g` (no `[0]` in PRE's hit key).
module m;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  initial begin \a+ .b.x = 5; #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
endmodule
module top;
  m u ();
  initial #2 $display("t=%0d", u.\a+ .b.x);
endmodule
