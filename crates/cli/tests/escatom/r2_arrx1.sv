// review2 probe: b1c_arrx with the instance array declared [1:2] (no element 0).
module sub; int x = 99; endmodule
module leaf; int x = 5; endmodule
module mid;
  leaf gl [1:2] ();
  initial #1 $display("r=%0d", gl.x);
endmodule
module top;
  sub gl ();
  mid u ();
endmodule
