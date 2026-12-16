// EA1 build, gem_prem9 F4-2: f5v with the instance first.
module m; int x = 1; endmodule
module top;
  m \a+[0]  ();
  if (1) begin : \a+ 
    localparam int V = 2;
    int y = V;
  end
  initial begin #1 $display("r=%0d %0d", \a+ .y, \a+[0] .x); end
  initial #100 $finish;
endmodule
