module t;
  parameter real R = 1.5;
  parameter string M = "ab";
  localparam logic [79:0] WIDE = 80'h1234_5678_9abc_def0_1234;
  int n;
  initial begin
    n = 1;
    $display("n4 %0.2f %s %h %0d", R * 2.0, M, WIDE, n);
  end
endmodule
