// B1G4 dl_sv: a dotted name whose first element is a body-local struct variable spelled like an instance (IEEE 23.7 a): a member select).
// Expected: dl_sv ux=4 then dl_sv top=9.
module sub; int x = 9; endmodule
module top;
  typedef struct { int x; } s_t;
  sub u();
  initial begin
    s_t u;
    u.x = 4;
    $display("dl_sv ux=%0d", u.x);
    #1 $display("dl_sv top=%0d", top.u.x);
    #1 $finish;
  end
endmodule
