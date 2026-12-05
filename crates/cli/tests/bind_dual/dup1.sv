module top;
  initial begin
    int x;
    int x;
    x = 3;
    $display("dup1 x=%0d", x);
    #1 $finish;
  end
  initial #50 begin $display("dup1 TIMEOUT"); $finish; end
endmodule
