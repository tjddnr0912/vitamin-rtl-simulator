// plan3 Q3 witness (B06InoutCopy, H05): a task's TOP-LEVEL initializer holds a with-iterator spelled like its inout formal
// (7.12: the iterator's scope is the with expression) ; the formal is written before any read, so its copy-in is dead
module top;
  int q[$];
  task automatic t(inout int r);
    int n = q.sum(r) with (r + 1);
    r = n;
  endtask
  initial begin
    q = '{1, 2, 3};
    begin
      automatic int x;
      t(x);
      $display("w_io x=%0d", x);
    end
    #1 $finish;
  end
  initial #50 begin $display("w_io TIMEOUT"); $finish; end
endmodule
