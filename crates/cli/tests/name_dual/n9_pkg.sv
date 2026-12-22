package p;
  int pv = 4;
  localparam int PC = 6;
  typedef enum int {A = 1, B = 2} e_t;
endpackage
module t;
  import p::*;
  e_t e;
  initial begin
    e = B;
    #1 $display("n9 %0d %0d %0d", pv, PC, e);
  end
endmodule
