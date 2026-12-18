module t;
  logic clk=0; integer q=0;
  always #5 clk=~clk;
  always @(posedge clk) q <= q+1;
  default clocking @(posedge clk); input q; endclocking
  initial begin repeat(4) @(posedge clk); $display("q=%0d", q); $finish; end
endmodule
