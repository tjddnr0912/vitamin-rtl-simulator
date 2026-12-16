// premise6 ja_pd (J0 a, the pair form): inside the module function \p::f, the dotted read `\g .x` goes first to the partner
// lookup_net_scoped(joined = `\g.x`), whose pkg_body_var arm reads package \p's escaped variable `\g.x` while cur_rtn_pkg = \p
// (rtn_key_pkg, Q-D) ; Q-B (hier_resolve) reads the escaped generate block \g . IEEE 5.6.1: `\g.x ` is one identifier, `\g .x` a path.
package \p+ ;
  int \g+.x  = 99;
endpackage
module top;
  if (1) begin : \g+ 
    int x = 5;
  end
  function automatic int \p+::f (input int k); return \g+ .x + k; endfunction
  initial #1 $display("r=%0d", \p+::f (0));
endmodule
