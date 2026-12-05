module top;
  if (1) begin : \a.b
    int x;
    initial begin x = 1; #1 $display("x=%0d", x); end
  end
  if (1) begin : \a
    if (1) begin : b
      int y;
      initial begin y = 2; #2 $display("y=%0d", y); end
    end
  end
endmodule
