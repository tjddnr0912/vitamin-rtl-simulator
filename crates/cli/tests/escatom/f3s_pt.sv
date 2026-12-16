// plan4 f3s (M2 H-ORDER, routines): plan3 f3 with the two calls swapped (the SCOPED call `\p ::f()` lowered first, its Pkg birth
// reaching the module's Bound `\p::f` before the direct call reads it).
package \p+ ; function int f(); return 99; endfunction endpackage
module top;
  function int \p+::f (); return 1; endfunction
  initial begin #1 $display("r=%0d %0d", \p+ ::f(), \p+::f ()); end
  initial #100 $finish;
endmodule
