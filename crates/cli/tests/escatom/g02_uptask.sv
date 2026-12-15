// IEEE 23.8 / 23.9: a task enabled without a path from a child module (upward routine search)
module leaf; int y; initial begin #1 t(y); $display("y=%0d", y); end endmodule
module top; task t(output int o); o = 77; endtask leaf u(); initial #5 $finish; endmodule
