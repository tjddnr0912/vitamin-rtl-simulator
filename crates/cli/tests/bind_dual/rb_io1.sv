// B1a root-block cell (B06InoutCopy gate.rs:192 ; B04Redeclares proofs.rs:477): an automatic block-local
// passed as an inout actual to a task whose body's top-level statement is a block redeclaring the formal.
module top;
  task automatic t1(inout int r);
    begin
      begin
        int r;
        r = 1;
      end
      r = 9;
    end
  endtask
  initial begin
    begin
      automatic int x;
      t1(x);
      $display("rb_io1 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("rb_io1 TIMEOUT"); $finish; end
endmodule
