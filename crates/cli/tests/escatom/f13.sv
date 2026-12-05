module top;
  if (1) begin : g
    function int f(); return 1; endfunction
    task f(); endtask
  end
  initial begin #1 $display("r=%0d", g.f()); $finish; end
endmodule
