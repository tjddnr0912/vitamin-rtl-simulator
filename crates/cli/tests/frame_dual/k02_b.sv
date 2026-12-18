module t;
  import p::*;
leaf u();
initial begin
    begin int a; int r; tk(r); a = 7; $display("S r=%0d a=%0d", r, a); end
    begin int a; a = 9; $display("T a=%0d", a); end
    $finish;
  end
endmodule
