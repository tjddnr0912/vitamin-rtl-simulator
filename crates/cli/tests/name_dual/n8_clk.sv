module t;
  logic clk = 0;
  logic [1:0] d = 2;
  clocking cb @(posedge clk);
    input d;
  endclocking
  initial begin
    #1 clk = 1;
    #1 $display("n8 d=%0d", cb.d);
  end
endmodule
