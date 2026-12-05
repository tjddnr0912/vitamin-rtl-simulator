// premise2 K1 (B15 extent): a package function's top-level initializer reads the package variable x ; a nested block declares x
package p;
  int x = 3;
  function automatic int f(input int a);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    return b + a;
  endfunction
endpackage
module top;
  import p::f;
  initial begin
    $display("pi1 r=%0d", f(1));
    #1 $finish;
  end
  initial #50 begin $display("pi1 TIMEOUT"); $finish; end
endmodule
