// B1a root-block cell (B17Module instance.rs:668): a process body whose top block declares a local
// spelled like a module variable, and a second process using the module variable.
module top;
  int m = 2;
  initial begin
    int m;
    m = 5;
    $display("rb_mod local m=%0d", m);
  end
  initial begin
    #1 $display("rb_mod module m=%0d", m);
    $finish;
  end
  initial #50 begin $display("rb_mod TIMEOUT"); $finish; end
endmodule
