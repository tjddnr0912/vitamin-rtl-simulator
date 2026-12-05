package p1; function int f(); return 1; endfunction endpackage
package p2; function int f(); return 2; endfunction endpackage
module top;
  import p1::*;
  import p2::*;
  generate
    function int f(); return 3; endfunction
  endgenerate
  initial begin #1 $display("r=%0d", f()); $finish; end
endmodule
