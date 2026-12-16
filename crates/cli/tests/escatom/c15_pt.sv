// plan5 c15 (N1, Q-B <-> the packed select-write reader packed_lval.rs, DOWN through a singleton): a part-select write in g ; top's
// whole read `g.\a .b.v` deferred to Q-B. Both vectors start at 8'h11 so PRE's merged answer is right by accident on g and t.
module top;
  if (1) begin : g
    logic [7:0] \a+.b.v = 8'h11;
    if (1) begin : \a+ 
      if (1) begin : b
        logic [7:0] v = 8'h11;
      end
    end
    initial begin \a+ .b.v[3:0] = 4'hA; #1 $display("g=%h q=%h", \a+ .b.v, \a+.b.v ); end
  end
  initial #2 $display("t=%h", g.\a+ .b.v);
  initial #10 $finish;
endmodule
