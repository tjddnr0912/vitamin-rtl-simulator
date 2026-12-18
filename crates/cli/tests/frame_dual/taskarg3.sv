module top;
  int r1, r2, r3;
  task tk(input int a, output int o);
    o = a + 1;
  endtask
  initial begin
    tk(1, r1);
    tk(10, r2);
    begin
      tk(100, r3);
    end
    $display("r=%0d %0d %0d", r1, r2, r3);
  end
endmodule
