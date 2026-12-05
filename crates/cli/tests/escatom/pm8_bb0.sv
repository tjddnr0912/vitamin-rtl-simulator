// premise8 bb0 (control): p and q both declare f and K ; top wildcard-imports both and declares f at MODULE level (Bound, before imports) ; f reads K
package p; localparam int K = 10; function int f(input int x); return x + K + 100; endfunction endpackage
package q; localparam int K = 20; function int f(input int x); return x + K + 200; endfunction endpackage
module top;
  import p::*; import q::*;
  localparam int K = 30;
  function int f(input int x); return x + K; endfunction
  initial begin #1 $display("r=%0d", f(1)); $finish; end
endmodule
