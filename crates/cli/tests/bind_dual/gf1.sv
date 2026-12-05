// premise2 K6 (GUARD-MOD): one process body in a generate-for, its block-local x per generate instance
module top;
  for (genvar i = 0; i < 2; i++) begin : g
    initial begin
      int x;
      x = i + 10;
      #1 $display("gf1 i=%0d x=%0d", i, x);
    end
  end
  initial #5 $finish;
  initial #50 begin $display("gf1 TIMEOUT"); $finish; end
endmodule
