module top;
  function automatic int f(input int a);
    int r;
    begin
      int t;
      t = a + 1;
      r = t * 2;
    end
    return r;
  endfunction
  initial begin
    $display("fn1 %0d", f(3));
    #1 $finish;
  end
endmodule
