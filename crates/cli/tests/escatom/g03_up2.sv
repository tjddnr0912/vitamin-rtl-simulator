// IEEE 23.8 c) / 23.9: two levels up; the middle module declares no f
module leaf; initial begin #1 $display("r=%0d", f(1)); end endmodule
module mid; leaf l(); endmodule
module top; function int f(int a); return a + 8; endfunction mid m(); initial #5 $finish; endmodule
