// B1G4 dl_label: a dotted name whose first element is a block label of the same body (IEEE 23.7 b) / 23.8 a) downward from the body).
// Expected: dl_label blkx=5 x=1.
module top;
  int x = 1;
  initial begin : outer
    begin : blk
      int x;
      x = 5;
    end
    $display("dl_label blkx=%0d x=%0d", blk.x, x);
    #1 $finish;
  end
endmodule
