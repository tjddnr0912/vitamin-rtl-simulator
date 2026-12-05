interface ifc;
  logic [7:0] d;
endinterface
module top;
  ifc i0();
  int x = 3;
  virtual ifc v;
  initial begin
    begin
      int v;
      v = x;
      $display("vf4 local v=%0d", v);
    end
  end
  initial begin
    v = i0;
    #1 v.d = 8'h5;
    #1 $display("vf4 i0=%0d", i0.d);
    $finish;
  end
  initial #50 begin $display("vf4 TIMEOUT"); $finish; end
endmodule
