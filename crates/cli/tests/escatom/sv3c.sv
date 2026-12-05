// agyverify4 F1-B2 control: sv3 with the module function renamed `\h[0$t` (no key shared with the generate task).
module top;
  function automatic int \h[0$t (int x); return x+1; endfunction
  if (1) begin : \g[0.$x 
    task automatic t(output int y); y = 99; endtask
    initial begin int v; t(v); $display("t=%0d", v); end
  end
  initial #1 $display("f=%0d", \h[0$t (1));
endmodule
