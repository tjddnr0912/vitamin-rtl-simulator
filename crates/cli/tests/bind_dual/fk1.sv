module top;
  initial begin
    for (int j = 0; j < 2; j++)
      fork
        automatic int k = j;
        #1 $display("fk1 k=%0d", k);
      join_none
    #5 $finish;
  end
  initial #50 begin $display("fk1 TIMEOUT"); $finish; end
endmodule
