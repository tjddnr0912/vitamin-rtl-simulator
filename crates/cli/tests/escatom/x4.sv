// r3 judge x4: plain twin of x3.
module m; int x = 7; endmodule
module top;
  m ab [0:1] ();
  initial begin #1 $display("r=%0d", ab [1].x); end
  initial #100 $finish;
endmodule
