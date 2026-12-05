interface ifc;
  logic [7:0] d;
endinterface
module top;
  ifc i0();
  ifc i1();
  virtual ifc v;
  initial begin
    virtual ifc v;
    v = i1;
    v.d = 8'h7;
  end
  initial begin
    v = i0;
    #1 v.d = 8'h5;
    #1 $display("vf1 i0=%0d i1=%0d", i0.d, i1.d);
    $finish;
  end
  initial #50 begin $display("vf1 TIMEOUT"); $finish; end
endmodule
