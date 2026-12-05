package \p ; typedef logic [7:0] t; endpackage
module top;
  typedef logic [3:0] \p::t ;
  \p ::t v;
  initial begin #1 $display("b=%0d", $bits(v)); end
  initial #100 $finish;
endmodule
