module top;
  initial begin : b1
    int x;
    x = 5;
  end
  initial #1 begin
    $display("nb1 rel=%0d abs=%0d", b1.x, top.b1.x);
    #1 $finish;
  end
  initial #50 begin $display("nb1 TIMEOUT"); $finish; end
endmodule
