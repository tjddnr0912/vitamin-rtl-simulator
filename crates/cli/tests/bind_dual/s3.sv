module top;
  initial begin : outer
    int x;
    x = 1;
    begin : inner
      int x;
      x = 2;
      $display("s3 inner x=%0d", x);
    end
    $display("s3 outer x=%0d", x);
    #1 $finish;
  end
  initial #50 begin $display("s3 TIMEOUT"); $finish; end
endmodule
