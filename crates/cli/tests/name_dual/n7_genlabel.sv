module t;
  genvar i;
  for (i = 0; i < 2; i = i + 1) begin : g
    wire w = i[0];
  end
  if (1) begin : h
    wire w = 1'b1;
  end
  initial #1 $display("n7 %b %b %b", g[0].w, g[1].w, h.w);
endmodule
