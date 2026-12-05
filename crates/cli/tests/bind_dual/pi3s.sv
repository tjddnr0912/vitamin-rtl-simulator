// plan3 Q3 witness (B16PkgTask, H05): premise2's pi3 body as a CALLEE of an imported task ; x is declared only in a nested
// block, so the top-level initializer's x binds nothing (23.9: illegal ; IV and VL refuse pi3)
package p;
  task automatic leaf(output int r);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    r = b;
  endtask
  task automatic root(output int r);
    leaf(r);
  endtask
endpackage
module top;
  import p::root;
  int r;
  initial begin
    root(r);
    $display("pi3s r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi3s TIMEOUT"); $finish; end
endmodule
