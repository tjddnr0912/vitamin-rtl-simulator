module m; int x = 1; endmodule
module top;
  if (1) begin : \a+
    int y = 2;
  end
  m \a+[0] ();
  initial begin #1 $display("r=%0d %0d", \a+ .y, \a+[0] .x); end
  initial #100 $finish;
endmodule
