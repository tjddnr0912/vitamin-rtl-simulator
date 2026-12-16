// r3 judge h5 = plan2 k7w body without $dumpvars (order A).
module leafx; int x = 1; endmodule
module leafy; int y = 2; endmodule
module mid; leafx b (); endmodule
module top;
  mid \a+  ();
  leafy \a+.b  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .y);
endmodule
