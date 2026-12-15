// IEEE 23.8 b) / 23.9: the nearest enclosing module wins: mid's f, not top's
module leaf; initial begin #1 $display("r=%0d", f(1)); end endmodule
module mid; function int f(int a); return a + 20; endfunction leaf l(); endmodule
module top; function int f(int a); return a + 30; endfunction mid m(); initial #5 $finish; endmodule
