// plan6 f11p: f11_blk with NO escaped name (a plain twin): h holds a named block declaring x ; h writes the one-atom `x = 5` at #1.
// IEEE 23.9 upward search from h: h declares no x (blk's x is local to blk) -> g's x. Expected r=5 h=5.
module top;
  if (1) begin : a
    if (1) begin : g
      int x = 1;
      if (1) begin : h
        initial begin : blk int x; x = 9; end
        initial #1 x = 5;
        initial #3 $display("h=%0d", x);
      end
      initial #2 $display("r=%0d", a.g.x);
    end
  end
  initial #10 $finish;
endmodule
