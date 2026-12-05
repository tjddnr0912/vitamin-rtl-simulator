package p1; int k = 10; function int f(); return k + 1; endfunction endpackage
module top;
  int k = 20;
  import p1::*;
  generate
    function int f(); return k + 3; endfunction
  endgenerate
  initial begin #1 $display("r=%0d", f()); $finish; end
endmodule
