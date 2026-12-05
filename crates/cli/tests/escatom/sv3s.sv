// agyverify4 F1-B2 same table: a module TASK `\g[0$t` and a task t in generate block `\g[0.$x` (gen_rtn_key forms `\g[0$t`, no `]$`).
module top;
  task automatic \g[0$t (output int y); y = 7; endtask
  if (1) begin : \g[0.$x 
    task automatic t(output int y); y = 99; endtask
    initial begin int v; t(v); $display("t=%0d", v); end
  end
  initial #1 begin int w; \g[0$t (w); $display("m=%0d", w); end
endmodule
