// B1a P19 reach cell (R8 tail, attributable): the inner block's statements hold one shape only — a class
// property spelled like the block-local (`c.x`, segment k = 1 of 2) ; a tail is not looked up, so B05Da's
// guard answers none here, where the same block without the property use is compared (fk1, s1, s3). The
// first text (cells/first/rb_tail.r1.sv) used a struct member: the parser lowers `s.x` of a known struct
// type to a part-select of `s` (msb origin Parser), so no use spelled `x` was left (guard compared, PRE = VL).
class C;
  int x;
endclass
module top;
  C c;
  initial begin
    c = new;
    begin
      automatic int x;
      x = 3;
      c.x = x + 1;
      $display("rb_tail x=%0d c.x=%0d", x, c.x);
    end
    #1 $finish;
  end
  initial #50 begin $display("rb_tail TIMEOUT"); $finish; end
endmodule
