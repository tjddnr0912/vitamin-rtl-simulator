// F2 rtn_scoped_pkg split_once("::") (rtn.rs:76) -> rtn_key_pkg (package.rs:1802): a MODULE function whose escaped name holds `::`, beside package \p
package \p+ ;
  localparam int X = 99;
endpackage
module top;
  localparam int X = 1;
  function automatic int \p+::f (input int k); return X + k; endfunction
  initial #1 $display("r=%0d", \p+::f (0));
endmodule
