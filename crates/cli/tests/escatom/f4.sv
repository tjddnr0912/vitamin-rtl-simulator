package p; function automatic int f(); $display("m=%m"); return 1; endfunction endpackage
module top;
  if (1) begin : g
    function automatic int f(); return 2; endfunction
    initial begin #1 $display("r=%0d", p::f()); end
  end
  initial #100 $finish;
endmodule
