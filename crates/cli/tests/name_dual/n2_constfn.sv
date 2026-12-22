module t;
  localparam logic [3:0] K = 4'd9;
  function automatic int f(int a);
    int r;
    r = a + K;
    if (K[0]) r = r + 1;
    return r;
  endfunction
  localparam int V = f(3);
  initial #1 $display("n2 V=%0d", V);
endmodule
