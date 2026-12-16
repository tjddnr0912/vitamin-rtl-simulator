// plan4 lnt1 (M5 NB3-4, Q-B / lookup_net_scoped pair): a net whose escaped name holds `.` (`\a.b.x`, one atom) beside generate `\a` -> `b`
// -> `x`. The read `\a .b.x` joins to the net's text exactly (route A, lookup_net_scoped, a text hit) ; IEEE names the generate's x.
module top;
  int \a+.b.x = 3;
  if (1) begin : \a+ 
    if (1) begin : b
      int x = 1;
    end
  end
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b.x );
  initial #100 $finish;
endmodule
