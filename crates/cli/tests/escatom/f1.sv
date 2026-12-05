module m; int x = 7; endmodule
module top;
  m \a$b [0:1] ();
  initial begin #1 $display("r=%0d", \a$b [1].x); end
  initial #100 $finish;
endmodule
