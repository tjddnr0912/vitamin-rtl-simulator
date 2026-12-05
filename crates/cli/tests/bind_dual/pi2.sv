// premise2 K1 (B16 extent): a package task's top-level initializer reads the package variable x ; a nested block declares x
package p;
  int x = 3;
  task automatic t(output int r);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    r = b;
  endtask
endpackage
module top;
  import p::t;
  int r;
  initial begin
    t(r);
    $display("pi2 r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi2 TIMEOUT"); $finish; end
endmodule
