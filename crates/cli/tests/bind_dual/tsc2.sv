package p;
  task automatic leaf(output int b);
    #1 b = 5;
  endtask
  task automatic root(output int b);
    leaf(b);
  endtask
endpackage
module top;
  import p::root;
  int r;
  initial begin
    root(r);
    $display("tsc2 r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("tsc2 TIMEOUT"); $finish; end
endmodule
