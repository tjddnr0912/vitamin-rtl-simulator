// B1a root-block cell (B08RetSel inline_fn.rs:770 ; B13Reduce inline_fn.rs:711): a static function with a
// 4-state return and a straight-line body (not framed: frames_classify.rs:52-79, body_needs_frame :40)
// whose block declares a local spelled like the function ; the return variable is never assigned
// (13.4.1: the implicit variable keeps its initial value).
module top;
  function logic [7:0] h(input logic [7:0] a);
    begin
      logic [7:0] h;
      h = a + 8'd1;
    end
  endfunction
  logic [7:0] r;
  initial begin
    r = h(8'd4);
    $display("rb_inl r=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("rb_inl TIMEOUT"); $finish; end
endmodule
