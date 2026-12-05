// plan3 Q3 witness (B16PkgTask, H05): premise2's pi2 body as a CALLEE of an imported task (package.rs:1890 asks B16 of
// each callee ; tsc3's shape) ; the top-level initializer reads the package variable x, a nested block declares x
package p;
  int x = 3;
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
    $display("pi2s r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi2s TIMEOUT"); $finish; end
endmodule
