module t #(parameter int D = 2);
  localparam signed [7:0] S = -8'sd4;
  localparam T = S >>> 1;
  wire [D-1:0] v = '1;
  if (D > 1) begin : g
    localparam int W = T + D;
    initial #1 $display("n1 T=%0d W=%0d v=%b", T, W, v);
  end
endmodule
