package \p+ ; function int f(); return 99; endfunction endpackage
module top;
  function int \p+::f (); return 1; endfunction
  initial begin #1 $display("r=%0d %0d", \p+::f (), \p+ ::f()); end
  initial #100 $finish;
endmodule
