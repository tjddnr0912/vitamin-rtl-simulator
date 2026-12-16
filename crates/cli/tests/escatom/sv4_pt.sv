// agy round 4 F1-C SV4: inside generate block g, a variable `\a.b.x` and a path \a .b.x ; from top, g.\a .b.x (CC-B claim)
module top;
  if (1) begin : g
    int \a+.b.x = 3;
    if (1) begin : \a+ 
      if (1) begin : b
        int x = 1;
      end
    end
    initial begin \a+ .b.x = 5; #1 $display("g=%0d q=%0d", \a+ .b.x, \a+.b.x ); end
  end
  initial #2 $display("t=%0d", g.\a+ .b.x);
endmodule
