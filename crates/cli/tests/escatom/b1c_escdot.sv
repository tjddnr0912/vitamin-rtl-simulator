// EA1 round c, agy F2-3 (a): an escaped generate-for label `\a.b ` inside the singleton g ; `\a.b [1].x` indexes the
// array (legal) and never writes `g[0]`.
module top;
  if (1) begin : g
    for (genvar i = 0; i < 2; i++) begin : \a.b 
      int x = i;
    end
    initial #1 $display("r=%0d", \a.b [1].x);
  end
endmodule
