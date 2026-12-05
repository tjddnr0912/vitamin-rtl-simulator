// agy round 4 F1-B1 SV1: two generate blocks `\a.b` and `b`, each with a function f$g (Gen-vs-Gen key collision claim)
module top;
  if (1) begin : \a.b 
    function automatic int f$g(); $display("%m"); return 1; endfunction
    initial $display("a=%0d", f$g());
  end
  if (1) begin : b
    function automatic int f$g(); $display("%m"); return 2; endfunction
    initial #1 $display("b=%0d", f$g());
  end
endmodule
