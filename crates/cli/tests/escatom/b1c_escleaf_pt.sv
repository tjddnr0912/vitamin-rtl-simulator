// EA1 round c, agy F2-3 (b): an escaped variable `\a[0].x ` in top beside a singleton generate block `\a ` (stored
// `a[0]`): the reference names the variable, one identifier (IEEE 1800-2017 5.6.1).
module top;
  if (1) begin : \a+ 
    int y = 1;
  end
  int \a+[0].x  = 7;
  initial #1 $display("r=%0d", \a+[0].x );
endmodule
