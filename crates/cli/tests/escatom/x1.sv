// r3 judge x1: one routine-key TEXT `a$b` born Bound in module ma and Import{p} in module mb (elaboration-wide origin map -> AMBIGUOUS
// after u2) ; u1 is elaborated before u2, u3 after: under R3 + EA2b, Q-D's answer for u1 and u3 can differ by instantiation order.
package p; function int a$b(int v); return v + 10; endfunction endpackage
module ma;
  function int a$b(int v); $display("m=%m"); return v + 1; endfunction
  initial begin int r; #1 r = a$b(1); $display("ma r=%0d", r); end
endmodule
module mb; import p::*; initial begin int r; #2 r = a$b(1); $display("mb r=%0d", r); end endmodule
module top; ma u1 (); mb u2 (); ma u3 (); initial #100 $finish; endmodule
