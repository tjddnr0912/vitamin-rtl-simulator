// plan3 Q3 control of w_io (B06InoutCopy, H05): the same shape, the iterator spelled `e`
module top;
  int q[$];
  task automatic t(inout int r);
    int n = q.sum(e) with (e + 1);
    r = n;
  endtask
  initial begin
    q = '{1, 2, 3};
    begin
      automatic int x;
      t(x);
      $display("w_io0 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("w_io0 TIMEOUT"); $finish; end
endmodule
