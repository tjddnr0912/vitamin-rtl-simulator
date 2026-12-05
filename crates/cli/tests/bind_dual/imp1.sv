package p;
  int x = 9;
endpackage
module top;
  initial begin
    int x;
    x = 1;
    begin
      import p::*;
      $display("imp1 inner x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("imp1 TIMEOUT"); $finish; end
endmodule
