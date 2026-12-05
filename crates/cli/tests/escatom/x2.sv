// r3 judge x2: plain twin of x1 (`ab`, no `$`).
package p; function int ab(int v); return v + 10; endfunction endpackage
module ma;
  function int ab(int v); $display("m=%m"); return v + 1; endfunction
  initial begin int r; #1 r = ab(1); $display("ma r=%0d", r); end
endmodule
module mb; import p::*; initial begin int r; #2 r = ab(1); $display("mb r=%0d", r); end endmodule
module top; ma u1 (); mb u2 (); ma u3 (); initial #100 $finish; endmodule
