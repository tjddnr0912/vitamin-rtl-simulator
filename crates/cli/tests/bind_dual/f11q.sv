// premise judge B1 r1: f11p with no block-local in h (control) - does PRE's resolver find g's x from h by itself ?
module top;
  if (1) begin : a
    if (1) begin : g
      int x = 1;
      if (1) begin : h
        initial #1 x = 5;
        initial #3 $display("h=%0d", x);
      end
      initial #2 $display("r=%0d", a.g.x);
    end
  end
  initial #10 $finish;
endmodule
