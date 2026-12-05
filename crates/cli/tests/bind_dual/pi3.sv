// premise2 K1 (B16 extent): a package task's top-level initializer reads x, declared only in a nested block (23.9: not visible there)
package p;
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
    $display("pi3 r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi3 TIMEOUT"); $finish; end
endmodule
