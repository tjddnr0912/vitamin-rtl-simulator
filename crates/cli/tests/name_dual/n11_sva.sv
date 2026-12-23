module t;
  logic clk = 0, rst = 0, a = 0, b = 0, c = 0;
  logic [3:0] n = 0;
  always #5 clk = ~clk;
  sequence s_ab;
    a ##1 b;
  endsequence
  property p_abc;
    @(posedge clk) disable iff (rst) a |=> b;
  endproperty
  ap0: assert property (p_abc);
  ap1: assert property (@(posedge clk) s_ab |-> c);
  ap2: assert property (@(posedge clk) disable iff (rst) (a && b) |-> ##1 c);
  covergroup cg @(posedge clk);
    cp_n: coverpoint n iff (!rst) { bins lo = {[0:7]}; bins hi = {[8:15]}; }
    cp_a: coverpoint a;
    cp_b: coverpoint b;
    x_ab: cross cp_a, cp_b;
  endgroup
  cg cgi = new();
  clocking cb @(posedge clk);
    input a;
  endclocking
  let both(x, y) = x && y;
  initial begin
    repeat (4) begin @(posedge clk); n <= n + 5; a <= ~a; b <= a; c <= b; end
    if (both(a, b)) $display("both");
    $display("a=%b", cb.a);
    $finish;
  end
endmodule
