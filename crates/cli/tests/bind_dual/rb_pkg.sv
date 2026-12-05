// B1a root-block cell (B15PkgFunc package.rs:1876 / inline_fn.rs:635 ; B16PkgTask package.rs:1890 ;
// B01RetVar pkg_scoped_frames.rs:343): package routines whose bodies hold a block redeclaring the
// function's name or a formal ; the task pair is tsc3's shape (a callee of an imported task).
package p;
  function automatic int pf(input int a);
    begin
      int pf;
      pf = 7;
    end
    return a + 1;
  endfunction
  task automatic leaf(output int b);
    begin
      int b;
      b = 1;
    end
    b = 5;
  endtask
  task automatic root(output int b);
    leaf(b);
  endtask
endpackage
module top;
  import p::root;
  import p::pf;
  int r1, r2, r3;
  initial begin
    r1 = p::pf(2);
    r2 = pf(5);
    root(r3);
    $display("rb_pkg r1=%0d r2=%0d r3=%0d", r1, r2, r3);
    #1 $finish;
  end
  initial #50 begin $display("rb_pkg TIMEOUT"); $finish; end
endmodule
