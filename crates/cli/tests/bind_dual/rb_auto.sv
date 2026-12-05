// B1a root-block cell (B05Da gate.rs:227 ; B03Hoist hoist.rs:264): automatic block-locals, one with a
// constant initializer, each redeclared by a nested block in the declaring block's statement list.
module top;
  initial begin
    begin
      automatic int t;
      automatic int k = 3;
      t = 1;
      begin
        automatic int t;
        automatic int k = 5;
        t = 2;
        $display("rb_auto inner t=%0d k=%0d", t, k);
      end
      $display("rb_auto outer t=%0d k=%0d", t, k);
    end
    #1 $finish;
  end
  initial #50 begin $display("rb_auto TIMEOUT"); $finish; end
endmodule
