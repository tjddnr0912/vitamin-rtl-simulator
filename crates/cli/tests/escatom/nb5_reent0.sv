// S-NB M5 control: nb5_reent without the collision (`\a.c`), every `$blk$` text one object.
module leaf #(parameter int V = 0);
  int x, z;
  initial begin
    int y = V + 10;
    x = y;
  end
  initial begin
    int y = V + 20;
    z = y;
  end
endmodule
module mid; leaf #(1) b (); endmodule
module top;
  mid \a  ();
  leaf #(2) \a.c  ();
  initial #1 $display("p=%0d q=%0d", \a .b.x, \a.c .x);
endmodule
