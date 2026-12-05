// premise2 j5: the plain twin of j4 (`a` for `\a `): $dumpvars(0, a.b) with a net z outside the scope.
module top;
  int z = 7;
  if (1) begin : a
    if (1) begin : b
      int y = 2;
    end
  end
  initial begin $dumpfile("w.vcd"); $dumpvars(0, a.b); #1 $display("y=%0d z=%0d", a.b.y, z); end
endmodule
