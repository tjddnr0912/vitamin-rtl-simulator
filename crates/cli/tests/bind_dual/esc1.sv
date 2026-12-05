module top;
  int w = 1;
  initial begin
    int \w ;
    \w = 2;
    $display("esc1 plain=%0d escaped=%0d", w, \w );
    #1 $finish;
  end
  initial #50 begin $display("esc1 TIMEOUT"); $finish; end
endmodule
