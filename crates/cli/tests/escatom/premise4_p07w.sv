// plan2 cell p07w: p07 + $dumpvars(0, top): wave direction of the lookup-merge class
// two distinct generate scopes whose storage texts could meet: block \a holding block b, and block \a.b, each with its own x
module top;
  if (1) begin : \a 
    if (1) begin : b
      int x = 1;
    end
  end
  if (1) begin : \a.b 
    int x = 2;
  end
  initial #1 $display("p=%0d q=%0d", \a .b.x, \a.b .x);
  initial begin $dumpfile("w.vcd"); $dumpvars(0, top); end
endmodule
