// B1a root-block cell (B11FrameSet ; B14WritesOut ; B08RetSel / B13Reduce on the inline lane): two
// functions whose bodies hold a block declaring a local spelled like the function (its return
// variable, 13.4.1) — one automatic, one static (a body the inline lane may take).
module top;
  function automatic int f(input int a);
    begin
      int f;
      f = a + 1;
    end
    f = a * 2;
  endfunction
  function int h(input int a);
    begin
      int h;
      h = 1;
    end
    h = a + 3;
  endfunction
  initial begin
    $display("rb_fn f=%0d h=%0d", f(3), h(4));
    #1 $finish;
  end
  initial #50 begin $display("rb_fn TIMEOUT"); $finish; end
endmodule
