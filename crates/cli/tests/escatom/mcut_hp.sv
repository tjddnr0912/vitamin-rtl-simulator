// plan2 cell mcut_hp: control for mcut_h — the same hierarchical call to a function named `ab` (no `$`)
module m;
  function int ab(input int v); return v + 1; endfunction
endmodule
module top;
  m u ();
  initial begin int r; #1 r = u.ab(3); $display("r=%0d", r); end
endmodule
