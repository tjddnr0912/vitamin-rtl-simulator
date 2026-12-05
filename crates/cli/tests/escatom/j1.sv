// premise2 j1: a generate block whose escaped label holds `.`, declaring a static task with an input and a static function with a local.
// Question: does PRE's VCD / output carry the generate routine key text (PRE `h[0]$t`), which EA3 re-forms from node segments?
module top;
  if (1) begin : \g.h 
    int r, s;
    task t(input int a); s = a + 10; endtask
    function int f(input int a); int k; k = a + 1; return k; endfunction
    initial begin r = f(1); t(2); end
  end
  initial #1 $display("r=%0d s=%0d", \g.h .r, \g.h .s);
  initial begin $dumpfile("w.vcd"); $dumpvars(0, top); end
endmodule
