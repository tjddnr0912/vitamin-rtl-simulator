module t;
  int x = 1;
  int r;
  function int f(int a);
    f = a + x;
  endfunction
  task tk(input int a, output int o);
    o = a + x;
  endtask
  initial begin
    begin : b
      int x;
      x = 5;
      r = x;
    end
    tk(r, r);
    $display("n10 r=%0d f=%0d", r, f(2));
  end
endmodule
