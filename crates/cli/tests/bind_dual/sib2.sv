module top;
  initial begin
    begin
      int y;
      y = 4;
    end
  end
  initial begin
    #1 $display("sib2 other y=%0d", y);
    #5 $finish;
  end
  initial #50 begin $display("sib2 TIMEOUT"); $finish; end
endmodule
