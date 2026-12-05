// EA1 build, gem_prem9 F3-U04 (FuncSegment): a local of a static function initialised from a module variable (the
// t0 safety test of a frame's static initializer walks the name out of the frame: frame_init_name_is_local_or_const ->
// has_func_segment).
module top;
  int n = 7;
  function int f(input int a);
    int s = n;
    s = s + a;
    return s;
  endfunction
  int r;
  initial begin #1 r = f(1); $display("r=%0d", r); end
  initial #100 $finish;
endmodule
