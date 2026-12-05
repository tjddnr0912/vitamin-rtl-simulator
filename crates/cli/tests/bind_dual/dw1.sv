// premise2 K1 (a04 DECL): the formal written first, then a with-iterator spelled like the formal (7.12: its scope is the with expression)
module top;
  int q[$];
  task automatic t(inout int r);
    int n;
    r = 5;
    n = q.sum(r) with (r + 1);
    $display("dw1 in t n=%0d", n);
  endtask
  initial begin
    q = '{1, 2, 3};
    begin
      automatic int x;
      t(x);
      $display("dw1 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("dw1 TIMEOUT"); $finish; end
endmodule
