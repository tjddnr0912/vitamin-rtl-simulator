module top;
  task automatic t(input int v);
    begin
      int k = 5;
      $display("ta1 k=%0d v=%0d", k, v);
      k = v;
    end
  endtask
  initial begin
    t(1);
    t(2);
    #1 $finish;
  end
  initial #50 begin $display("ta1 TIMEOUT"); $finish; end
endmodule
