// r3 judge h3 = plan3 f6 (order A).
package p1; int x; endpackage
package p2; int x; endpackage
module c; import p1::*; import p2::*; endmodule
module mid; c b (); endmodule
module leaf; int x = 2; initial begin #1 $display("x=%0d", x); end endmodule
module top;
  mid \a+ ();
  leaf \a+.b ();
  initial #100 $finish;
endmodule
