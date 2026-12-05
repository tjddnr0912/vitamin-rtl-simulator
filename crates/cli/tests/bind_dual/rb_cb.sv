// B1a root-block cell (B02Callee gate.rs:515 via multidriver's call hooks ; B03Mdrv): a variable with an
// initializer, an always_comb that calls a task whose body holds a nested block declaring a local
// spelled like that variable (the task writes only its local).
module top;
  int y = 7;
  task automatic wr();
    begin
      begin
        int y;
        y = 3;
      end
    end
  endtask
  always_comb begin
    wr();
  end
  initial begin
    #1 $display("rb_cb y=%0d", y);
    $finish;
  end
  initial #50 begin $display("rb_cb TIMEOUT"); $finish; end
endmodule
