// B1G4 ds_same: `disable t` inside a block labelled t inside task t (IEEE 9.6.2 + 23.8: the nearer scope named t is the block).
// Expected: ds_same y=3 (the block is disabled, the task goes on).
module top;
  int y = 0;
  task t();
    begin : t
      y = 1;
      disable t;
      y = 2;
    end
    y = 3;
  endtask
  initial begin t(); $display("ds_same y=%0d", y); #1 $finish; end
endmodule
