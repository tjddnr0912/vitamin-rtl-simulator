// b10-s4 spike witness for census T3 #13: a clocking block `cb` with item `sig` beside a child
// instance `cb` that holds a net `sig` (one scope, two declarations of `cb`: IEEE 1800-2017 23.9 /
// 14.3 -- a clocking block identifier and an instance name share the module's name space).
module child(input logic clk);
  logic sig;
  initial sig = 1'b1;
endmodule
module top;
  logic clk = 0;
  logic sig = 0;
  always #5 clk = ~clk;
  child cb(.clk(clk));
  clocking cb @(posedge clk);
    input sig;
  endclocking
  initial begin
    #12;
    $display("cb.sig=%b", cb.sig);
    $finish;
  end
endmodule
