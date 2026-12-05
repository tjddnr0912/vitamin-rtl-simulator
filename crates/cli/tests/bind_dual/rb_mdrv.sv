// B1a root-block cell (B03Mdrv multidriver.rs:603, call_body_writes_whole): an always_comb calls a task
// whose body holds a nested block declaring an array spelled like the module variable the process
// writes, written by element only (no whole write, no body-level declaration: PRE's checks before
// the shadow at :588-:601 do not answer it).
module top;
  int m;
  int y = 0;
  task automatic wr();
    begin
      begin
        int m [2];
        m[0] = 3;
        y = m[0];
      end
    end
  endtask
  always_comb begin
    m = 1;
    wr();
  end
  initial begin
    #1 $display("rb_mdrv m=%0d y=%0d", m, y);
    $finish;
  end
  initial #50 begin $display("rb_mdrv TIMEOUT"); $finish; end
endmodule
