// plan5 c11 (N1, routine pair: Q-B over hier_funcs, DOWN through a singleton): an escaped function `\a.b.f` in g beside block
// \a -> b -> f. The call in g `\a .b.f(1)` and top's `g.\a .b.f(1)` both name block b's f (IEEE 23.6) ; which body does each reach?
module top;
  if (1) begin : g
    function automatic int \a.b.f (input int v); return v + 100; endfunction
    if (1) begin : \a 
      if (1) begin : b
        function automatic int f (input int v); return v + 1; endfunction
      end
    end
    initial #1 $display("g=%0d", \a .b.f(1));
  end
  initial #2 $display("t=%0d", g.\a .b.f(1));
  initial #10 $finish;
endmodule
