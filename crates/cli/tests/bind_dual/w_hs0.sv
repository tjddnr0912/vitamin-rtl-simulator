// plan3 Q3 control of w_hs (B01Hoist, X01): the same shape, the iterator spelled `e`
module top;
  int q[$];
  initial begin
    q = '{1, 2, 3};
    begin
      int s;
      s = 4;
      begin
        string s;
        automatic int n = q.sum(e) with (e + 1);
        $display("w_hs0 inner n=%0d", n);
      end
      $display("w_hs0 outer s=%0d", s);
    end
    #1 $finish;
  end
  initial #50 begin $display("w_hs0 TIMEOUT"); $finish; end
endmodule
