// B1a reach cell (B04Redeclares false ; B03Inout B05Inout B02Inout proofs.rs:497 :500 :528 — `k = 2`
// neither writes nor calls, so :528's branch is taken ; the call then comes before the formal's write ;
// B02Callee gate.rs:515): the inout callee does not redeclare its formal ; it calls a task whose body
// holds a nested block declaring the formal's spelling (not a body-level declaration, which PRE's own
// check at gate.rs:512-517 answers before the shadow).
module top;
  int g;
  task automatic t3();
    begin
      begin
        int r;
        r = 4;
      end
    end
  endtask
  task automatic t2(inout int r);
    int k;
    k = 2;
    t3();
    r = 9 + k;
  endtask
  initial begin
    begin
      automatic int x;
      t2(x);
      $display("rb_io2 x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("rb_io2 TIMEOUT"); $finish; end
endmodule
