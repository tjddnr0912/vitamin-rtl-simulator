// plan7 K8 pin: a STATIC module task whose escaped name holds `::` reads x (inline task path, inline_task.rs:422 rtn_key_pkg) ;
// the task variant of ja_pv. PRE keeps the package window ; IEEE: the module's x.
package \p ;
  int x = 99;
endpackage
module top;
  int x = 1;
  task \p::t (input int k, output int o); o = x + k; endtask
  initial begin
    int r;
    #1 \p::t (0, r);
    $display("r=%0d", r);
  end
  initial #1000 $finish;
endmodule
