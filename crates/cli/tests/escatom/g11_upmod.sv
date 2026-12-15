// IEEE 23.8 upward reference by module_identifier.item_name for a function: `top.f(...)` from inside leaf
module leaf; initial begin #1 $display("r=%0d", top.f(3)); end endmodule
module top; function int f(int a); return a + 60; endfunction leaf u(); initial #5 $finish; endmodule
