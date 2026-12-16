// premise6 ja_pv (J0 a): lookup_net_scoped's first arm pkg_body_var (scope.rs:419 ; pkg_body_scope.rs:181-193) reads cur_rtn_pkg,
// pushed from rtn_key_pkg (package.rs:1801-1805 -> lexscope::rtn_scoped_pkg, Q-D, flipped in EA2b): a MODULE function whose escaped
// name holds `::`, beside package \p holding a VARIABLE x (n07 is the localparam twin: pkg_body_const_route).
package \p+ ;
  int x = 99;
endpackage
module top;
  int x = 1;
  function automatic int \p+::f (input int k); return x + k; endfunction
  initial #1 $display("r=%0d", \p+::f (0));
endmodule
