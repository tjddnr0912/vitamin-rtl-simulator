// a variable \b.c of instance \a beside instance \a.b's variable c: keys top.\a + \b.c and top.\a.b + c
module m1; int \b.c  = 5; endmodule
module m2; int c = 6; endmodule
module top;
  m1 \a  ();
  m2 \a.b  ();
  initial #1 $display("p=%0d q=%0d", \a .\b.c , \a.b .c);
endmodule
