// plan3 Q3 witness (B01RetVar, H05): a package function's TOP-LEVEL initializer holds a with-iterator spelled like the function
// (7.12: the iterator's scope is the with expression ; 13.4.1: the implicit variable named like the function is not read there)
package p;
  int q[3];
  function automatic int f(input int a);
    int n = q.sum(f) with (f + a);
    f = n;
  endfunction
endpackage
module top;
  import p::*;
  initial begin
    q = '{1, 2, 3};
    $display("w_rv r=%0d", p::f(1));
    #1 $finish;
  end
  initial #50 begin $display("w_rv TIMEOUT"); $finish; end
endmodule
