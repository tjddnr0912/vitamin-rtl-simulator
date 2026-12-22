module t;
  int d[];
  int q[$];
  int i;
  initial begin
    d = new[3];
    d[1] = 7;
    q.push_back(d[1]);
    i = d.size() + q.size() + q[0];
    $display("n3 i=%0d", i);
  end
endmodule
