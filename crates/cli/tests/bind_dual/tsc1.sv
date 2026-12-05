package p;
  task automatic leaf(output int b);
    #1 b = 5;
  endtask
  task automatic root(output int b);
    leaf(b);
  endtask
endpackage
module top;
  int r;
  initial begin
    p::root(r);
    $display("tsc1 r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("tsc1 TIMEOUT"); $finish; end
endmodule
