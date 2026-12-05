// premise2 K1 (a04 DECL): a formal named `item`, written first, then the implicit iterator `item` (7.12)
module top;
  int q[$];
  task automatic t(inout int item);
    int n;
    item = 5;
    n = q.sum() with (item + 1);
    $display("dw2 in t n=%0d", n);
  endtask
  initial begin
    q = '{1, 2, 3};
    begin
      automatic int x;
      t(x);
      $display("dw2 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("dw2 TIMEOUT"); $finish; end
endmodule
