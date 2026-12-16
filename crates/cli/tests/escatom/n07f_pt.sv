// plan4 n07f (M2/M3 collision by mechanism, rule R2(a)): ground n07 with package \p now DECLARING a routine f, so a Pkg birth COULD
// form the text `\p::f` (R2(a) marks the module's Bound `\p::f` AMBIGUOUS at its birth -> PRE kept) ; n07 itself (no f in \p) moves.
package \p+ ;
  localparam int X = 99;
  function int f (input int k); return 50 + k; endfunction
endpackage
module top;
  localparam int X = 1;
  function automatic int \p+::f (input int k); return X + k; endfunction
  initial #1 $display("r=%0d", \p+::f (0));
endmodule
