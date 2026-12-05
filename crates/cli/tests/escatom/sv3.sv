// agy round 4 F1-B2 SV3: a module function `\g[0$t` and a task t in generate block `\g[0.$x` (cross-table collision claim)
module top;
  function automatic int \g[0$t (int x); return x+1; endfunction
  if (1) begin : \g[0.$x 
    task automatic t(output int y); y = 99; endtask
    initial begin int v; t(v); $display("t=%0d", v); end
  end
  initial #1 $display("f=%0d", \g[0$t (1));
endmodule
