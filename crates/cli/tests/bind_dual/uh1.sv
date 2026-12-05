module top;
  initial begin
    int x;
    x = 3;
  end
  initial #1 begin $display("uh1 hier x=%0d", top.x); #1 $finish; end
  initial #50 begin $display("uh1 TIMEOUT"); $finish; end
endmodule
