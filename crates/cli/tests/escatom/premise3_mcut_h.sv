// plan2 cell mcut_h: M-CUT — a module function whose plain name holds `$` (legal, IEEE 5.6) called hierarchically (PRE's text cut calls it generate-scoped)
module m;
  function int a$b(input int v); return v + 1; endfunction
endmodule
module top;
  m u ();
  initial begin int r; #1 r = u.a$b(3); $display("r=%0d", r); end
endmodule
