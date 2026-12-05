// plan3 Q3 witness (B15PkgFunc, H05): premise2's pi1 called by its PACKAGE-SCOPED name (inline_pkg_function, inline_fn.rs:635
// asks B15 of the root) ; the top-level initializer reads the package variable x, a nested block declares x (23.9: not visible there)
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
  initial begin
    $display("pi1s r=%0d", p::f(1));
    #1 $finish;
  end
  initial #50 begin $display("pi1s TIMEOUT"); $finish; end
endmodule
