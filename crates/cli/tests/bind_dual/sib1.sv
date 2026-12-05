module top;
  initial begin
    int x;
    x = 4;
    #2 $display("sib1 own x=%0d", x);
  end
  initial begin
    #1 $display("sib1 other x=%0d", x);
    #5 $finish;
  end
  initial #50 begin $display("sib1 TIMEOUT"); $finish; end
endmodule
