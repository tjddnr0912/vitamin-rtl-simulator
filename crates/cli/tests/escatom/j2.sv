// premise2 j2: escaped generate label `\g.h` and plain generate block `h`, each declaring its own function f (IEEE 27.3: two scopes).
// PRE's gen_rtn_key splits `\g.h[0]` at `.` and keeps `h[0]`, so both keys may read `h[0]$f`.
module top;
  if (1) begin : \g.h 
    function int f(input int a); return a + 1; endfunction
    int r;
    initial r = f(1);
  end
  if (1) begin : h
    function int f(input int a); return a + 2; endfunction
    int r;
    initial r = f(1);
  end
  initial #1 $display("p=%0d q=%0d", \g.h .r, h.r);
endmodule
