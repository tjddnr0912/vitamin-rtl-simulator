module top;
  int a = 5;
  task automatic t(inout int r);
    begin
      begin
        int r;
        r = 1;
      end
      $display("ic1 in t r=%0d", r);
      r = 9;
    end
  endtask
  initial begin
    t(a);
    $display("ic1 after a=%0d", a);
    #1 $finish;
  end
  initial #50 begin $display("ic1 TIMEOUT"); $finish; end
endmodule
