// README c11_dowhile: do-while desugar (hdl-parser stmt_ctl.rs:479-510: body CLONED with the same spans) whose body block declares an unpacked `int arr[2]`, inside an AUTOMATIC task (framed: frames_blocal.rs:54-63 coalesces the second clone's slot and marks it frame_array_local). IEEE 12.7.5: `D r=3`.
module t;
  task automatic tk(output int r);
    int i;
    i = 0;
    do begin
      int arr[2];
      arr[0] = i;
      arr[1] = arr[0] + 1;
      i = arr[1];
    end while (i < 3);
    r = i;
  endtask
  int r;
  initial begin tk(r); $display("D r=%0d", r); $finish; end
endmodule
