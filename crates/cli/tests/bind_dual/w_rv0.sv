// plan3 Q3 control of w_rv (B01RetVar, H05): the same shape, the iterator spelled `e`
package p;
  int q[3];
  function automatic int f(input int a);
    int n = q.sum(e) with (e + a);
    f = n;
  endfunction
endpackage
module top;
  import p::*;
  initial begin
    q = '{1, 2, 3};
    $display("w_rv0 r=%0d", p::f(1));
    #1 $finish;
  end
  initial #50 begin $display("w_rv0 TIMEOUT"); $finish; end
endmodule
