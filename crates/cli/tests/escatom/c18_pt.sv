// plan5 N2: the node PRE's walk reaches with its [0] (escaped block \a.g, renamed \a.g[0]) is OFF the record chain
// (top -> \a -> g -> \c). The write `\c .y` inside \a.g stays on lookup_net_scoped ; g's read `\a .g.\c .y` is Q-B.
module top;
  if (1) begin : \a+ 
    if (1) begin : g
      if (1) begin : \c+ 
        int y = 1;
      end
      if (1) begin : \a+.g 
        int \c+.y = 3;
        initial \c+ .y = 5;
      end
      initial #1 $display("r=%0d q=%0d", \a+ .g.\c+ .y, \a+.g .\c+.y );
    end
  end
  initial #10 $finish;
endmodule
