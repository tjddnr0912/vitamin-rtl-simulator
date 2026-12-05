// premise8 bb2: p and q both declare f and K ; top wildcard-imports both (PRE removes f: package.rs:2020-2023, rtn_pkg[f]=p stays) and declares f in a generate REGION (Gen birth at the bare key, generate.rs:867, into the vacated key) ; f reads K
package p; localparam int K = 10; function int f(input int x); return x + K + 100; endfunction endpackage
package q; localparam int K = 20; function int f(input int x); return x + K + 200; endfunction endpackage
module top;
  import p::*; import q::*;
  localparam int K = 30;
  generate
    function int f(input int x); return x + K; endfunction
  endgenerate
  initial begin #1 $display("r=%0d", f(1)); $finish; end
endmodule
