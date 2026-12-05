// B1a E04 / R7 reach cell, both randomize-with forms, attributable: each inner block's statements hold one
// shape only — a constraint use of `x` under `with` (the statement form, then the expression form) ; the
// class property `c.x` is read OUTSIDE the inner blocks, so no tail use spelled `x` sits in B05Da's value
// (the first text, cells/first/rb_rw.r1.sv, read `c.x` inside the blocks: its guard fire was not attributable).
class C;
  rand int x;
  int y = 5;
endclass
module top;
  C c;
  int ok1, ok2;
  initial begin
    c = new;
    begin
      automatic int x;
      x = 100;
      c.randomize() with { x < y; x > 0; };
      $display("rb_rw stmt local x=%0d", x);
    end
    ok1 = (c.x > 0 && c.x < 5);
    begin
      automatic int x;
      x = 200;
      if (c.randomize() with { x < y; x > 0; })
        $display("rb_rw expr local x=%0d", x);
    end
    ok2 = (c.x > 0 && c.x < 5);
    $display("rb_rw ok1=%0d ok2=%0d", ok1, ok2);
    #1 $finish;
  end
  initial #50 begin $display("rb_rw TIMEOUT"); $finish; end
endmodule
