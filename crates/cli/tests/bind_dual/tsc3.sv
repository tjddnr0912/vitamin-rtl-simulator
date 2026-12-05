package p;
  task automatic leaf(output int b);
    b = 5;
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
    $display("tsc3 r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("tsc3 TIMEOUT"); $finish; end
endmodule
