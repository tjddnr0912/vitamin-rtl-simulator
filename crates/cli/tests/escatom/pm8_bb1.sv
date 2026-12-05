// premise8 bb1: one wildcard import p::* (p declares f and K) ; top declares f in a generate REGION (no block, IEEE 27.3 transparent) ; f reads K
package p; localparam int K = 10; function int f(input int x); return x + K + 100; endfunction endpackage
module top;
  import p::*;
  localparam int K = 30;
  generate
    function int f(input int x); return x + K; endfunction
  endgenerate
  initial begin #1 $display("r=%0d", f(1)); $finish; end
endmodule
