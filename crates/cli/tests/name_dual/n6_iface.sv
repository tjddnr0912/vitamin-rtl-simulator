interface bus;
  logic [3:0] a;
endinterface
module c(bus b);
  initial #1 $display("n6 a=%0d", b.a);
endmodule
module t;
  bus u();
  c x(.b(u));
  initial u.a = 5;
endmodule
