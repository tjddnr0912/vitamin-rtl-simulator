// plan3 Q3 witness (B01RetVar, H05) by the CALLEE route: f's top-level initializer holds a with-iterator spelled
// like f's return variable ; f is reached as a callee of the package-scoped call p::g(1) (pkg_scoped_frames.rs's
// late callees, filtered by frame_widening_excluded -> return_var_read_before_write, B01RetVar's asker)
package p;
  int q[3];
  function automatic int f(input int a);
    int n = q.sum(f) with (f + a);
    f = n;
  endfunction
  function automatic int g(input int a);
    return f(a);
  endfunction
endpackage
module top;
  import p::*;
  initial begin
    q = '{1, 2, 3};
    $display("w_rvc r=%0d", p::g(1));
    #1 $finish;
  end
  initial #50 begin $display("w_rvc TIMEOUT"); $finish; end
endmodule
