// premise3 x5: routine text `f$g` born Bound in module ma and Import{p} in module mb (one elaboration-wide origin map) ; ma instantiated FIRST ; hierarchical call into ma
package p; function int f$g(input int v); return v + 10; endfunction endpackage
module ma; function automatic int f$g(input int v); return v + 1; endfunction endmodule
module mb; import p::*; initial begin int r; #2 r = f$g(1); $display("mb r=%0d", r); end endmodule
module top;
  ma u1 ();
  mb u0 ();
  initial #5 $display("h1=%0d", u1.f$g(1));
  initial #100 $finish;
endmodule
