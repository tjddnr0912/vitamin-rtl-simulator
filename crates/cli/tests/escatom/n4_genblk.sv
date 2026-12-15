// b9-nb-plan1 U1 cell n4_genblk (addendum A4): an unnamed generate block is named genblk<n> (IEEE 1800-2017 27.6).
module top;
  if (1) begin int x = 3; end
  initial #1 $display("r=%0d", genblk1.x);
endmodule
