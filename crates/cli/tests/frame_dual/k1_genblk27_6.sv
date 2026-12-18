// 27.6: an unnamed generate block whose implicit name genblk2 conflicts with an explicit name genblk2 is named genblk02.
module top;
  if (1) begin : genblk2
    int x = 5;
  end
  if (1) begin
    int y = 7;
  end
  initial #1 $display("x=%0d y=%0d", genblk2.x, genblk02.y);
endmodule
