interface ifc;
  logic [7:0] d;
endinterface
module top;
  ifc i0();
  virtual ifc v;
  initial begin
    int x;
    v = i0;
    x = 3;
    v.d = 8'h5;
    #1 $display("vif1 %0d %0d", i0.d, x);
    $finish;
  end
endmodule
