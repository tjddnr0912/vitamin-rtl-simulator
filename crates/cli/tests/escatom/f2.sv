module top;
  if (1) begin : \a$b
    int p = 1;
  end
  if (1) begin : c
    int q = 2;
  end
  initial begin $dumpfile("o.vcd"); $dumpvars(0, top.\a$b ); #1; end
  initial #100 $finish;
endmodule
