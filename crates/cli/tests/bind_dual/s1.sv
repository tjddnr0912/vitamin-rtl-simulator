module top;
  initial begin
    int x;
    x = 1;
    begin
      int x;
      x = 2;
      $display("s1 inner x=%0d", x);
    end
    $display("s1 outer x=%0d", x);
    #1 $finish;
  end
  initial #50 begin $display("s1 TIMEOUT"); $finish; end
endmodule
