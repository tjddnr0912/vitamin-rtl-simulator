module top;
  int b = 7;
  initial begin
    automatic int a = b;
    automatic int b = 2;
    $display("bd1 a=%0d b=%0d", a, b);
    #1 $finish;
  end
  initial #50 begin $display("bd1 TIMEOUT"); $finish; end
endmodule
