// premise3 x5s: x5 with the two instantiations swapped (mb FIRST)
package p; function int f$g(input int v); return v + 10; endfunction endpackage
module ma; function automatic int f$g(input int v); return v + 1; endfunction endmodule
module mb; import p::*; initial begin int r; #2 r = f$g(1); $display("mb r=%0d", r); end endmodule
module top;
  mb u0 ();
  ma u1 ();
  initial #5 $display("h1=%0d", u1.f$g(1));
  initial #100 $finish;
endmodule
