// B1a root-block cell (B07Defer, hoist.rs:602 / :699): a block under a timing control whose local is
// read by a deferred print, its statement list holding a nested block redeclaring the spelling.
module top;
  initial #1 begin
    int w;
    w = 1;
    begin
      int w;
      w = 2;
      $strobe("rb_defer inner w=%0d", w);
    end
    $strobe("rb_defer outer w=%0d", w);
  end
  initial #5 $finish;
  initial #50 begin $display("rb_defer TIMEOUT"); $finish; end
endmodule
