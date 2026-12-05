// premise2 K1 control: an inout formal written first, no with-iterator ; caller passes an automatic block-local
module top;
  int q[$];
  task automatic t(inout int r);
    int n;
    r = 5;
    n = r + 1;
    $display("dw0 in t n=%0d", n);
  endtask
  initial begin
    q = '{1, 2, 3};
    begin
      automatic int x;
      t(x);
      $display("dw0 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("dw0 TIMEOUT"); $finish; end
endmodule
