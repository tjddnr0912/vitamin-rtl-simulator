// B1G4 dl_up: inside a task body, a dotted name whose first element is an ENCLOSING MODULE's name (IEEE 23.8 module_identifier.item_name),
// with a task-local of the tail's spelling. Expected: dl_up r=5.
module mid; int y = 5; leaf l(); endmodule
module leaf;
  int r;
  task automatic t();
    int y = 7;
    r = mid.y;
  endtask
  initial begin t(); $display("dl_up r=%0d", r); #1 $finish; end
endmodule
module top; mid m(); endmodule
