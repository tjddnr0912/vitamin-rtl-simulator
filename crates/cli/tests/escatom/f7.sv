package pk; function int stat(int a); int x; x = x + a; return x; endfunction endpackage
interface ifc #(parameter int P = 1); initial $display("s=%0d", pk::stat(P)); endinterface
module top;
  ifc #(10) u1 ();
  ifc #(10) u2 ();
  ifc #(10) u3 ();
  initial #100 $finish;
endmodule
