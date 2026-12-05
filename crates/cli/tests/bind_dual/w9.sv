module top;
  int i = 100;
  int x;
  initial begin
    for (int i = 0; i < 1; i++) begin
      fork
        begin x = @(i) 7; end
        begin #1 i = 5; end
      join
      $display("w9 x=%0d loop_i=%0d", x, i);
    end
    $display("w9 module i=%0d", i);
    #1 $finish;
  end
  initial #10 begin $display("w9 TIMEOUT x=%0d", x); $finish; end
endmodule
