// B3r plan2 Q2 gen cell wave_GF_d1: pos=GF shape=d1 body='a.b' use=wave mode=wave
module top;
  for (genvar i = 0; i < 1; i = i + 1) begin : \a.b 
    logic [3:0] w = 4'h5;
    function int f(input int k); int s; s = k + w; return s; endfunction
    initial #1 $display("f=%0d", f(1));
  end
  initial begin $dumpfile("w.vcd"); $dumpvars; #2 $finish; end
endmodule
