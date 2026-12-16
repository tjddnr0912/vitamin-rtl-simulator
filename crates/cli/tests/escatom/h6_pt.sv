// r3 judge h6 = k7 with the two instantiations swapped.
module leafx; int x = 1; endmodule
module leafy; int y = 2; endmodule
module mid; leafx b (); endmodule
module top;
  leafy \a+.b  ();
  mid \a+  ();
  initial #1 $display("p=%0d q=%0d", \a+ .b.x, \a+.b .y);
endmodule
