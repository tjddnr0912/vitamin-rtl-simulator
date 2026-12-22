module t;
  string s[2] = '{"aa", "bb"};
  string z;
  int k;
  initial begin
    k = 1;
    z = s[k];
    $display("n5 %s %0d", z, s[0].len());
  end
endmodule
