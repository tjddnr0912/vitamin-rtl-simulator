// plan2 cell k5w: k5 + $dumpvars(0, top): a PRE-right cell of the same shape
// p07's shape with equal values: block \a holding block b, and block \a.b, each with its own x = 2 (PRE merges the two x)
module top;
  if (1) begin : \a 
    if (1) begin : b
      int x = 2;
    end
  end
  if (1) begin : \a.b 
    int x = 2;
  end
  initial #1 $display("p=%0d q=%0d", \a .b.x, \a.b .x);
  initial begin $dumpfile("w.vcd"); $dumpvars(0, top); end
endmodule
