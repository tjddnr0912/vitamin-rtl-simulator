// IEEE 23.8 / 23.9: a function called without a path from a module instantiated under another
module leaf; initial begin #1 $display("r=%0d", f(2)); end endmodule
module top; function int f(int a); return a + 40; endfunction leaf u(); initial #5 $finish; endmodule
