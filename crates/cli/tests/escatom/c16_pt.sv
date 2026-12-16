// plan5 c16 (N1, Q-B <-> lookup_net_scoped, DOWN through an INTERFACE PORT to a nested interface instance): the escaped net `\a.x`
// and the nested instance `\a`'s x share one text `top.i.\a.x` (and one port alias text `top.r.p.\a.x`).
interface leaf_if;
  int x = 1;
endinterface
interface ifc;
  int \a+.x = 3;
  leaf_if \a+ ();
  initial begin \a+ .x = 5; #1 $display("i=%0d q=%0d", \a+ .x, \a+.x ); end
endinterface
module rd(ifc p);
  initial #2 $display("r=%0d s=%0d", p.\a+ .x, p.\a+.x );
endmodule
module top;
  ifc i ();
  rd r (.p(i));
  initial #3 $display("t=%0d", i.\a+ .x);
  initial #10 $finish;
endmodule
