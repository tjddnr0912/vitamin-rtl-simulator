// plan5 N2: c18's write side (as sv4w to sv4): g writes `\a .g.\c .y` (Q-B) ; the read `\c .y` inside \a.g stays on lookup_net_scoped.
module top;
  if (1) begin : \a+ 
    if (1) begin : g
      if (1) begin : \c+ 
        int y = 1;
      end
      if (1) begin : \a+.g 
        int \c+.y = 3;
        initial #1 $display("p=%0d q=%0d", \c+ .y, \c+.y );
      end
      initial \a+ .g.\c+ .y = 5;
    end
  end
  initial #10 $finish;
endmodule
