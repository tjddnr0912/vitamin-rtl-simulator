// B1a owed cell lb1 (PB52, P24 labels at a GUARD-SET site, the frame path): a static function whose body holds a
// named block `blk` and a use spelled like that label — the head of the dotted name `blk.x` (23.7, 23.8: a name
// whose first element is a block label of the same scope, downward) ; a use spelled like a label is not ruled.
module top;
  function int f(input int a);
    int r;
    r = a;
    begin : blk
      int x;
      x = a + 1;
    end
    r = r + blk.x;
    return r;
  endfunction
  initial begin
    $display("lb1 %0d", f(3));
    #1 $finish;
  end
  initial #50 begin $display("lb1 TIMEOUT"); $finish; end
endmodule
