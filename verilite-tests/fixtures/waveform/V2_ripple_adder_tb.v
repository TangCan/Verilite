`timescale 1ns/1ns

module v2_ripple_adder_tb;
  reg [3:0] a;
  reg [3:0] b;
  wire [7:0] wide;

  v2_width_top dut (.a(a), .b(b), .wide(wide));

  initial begin
    a = 4'b0011; b = 4'b0100; #1 $display("%0d wide=%b", $time, wide);
    a = 4'b0101; b = 4'b0110; #1 $display("%0d wide=%b", $time, wide);
    a = 4'b1111; b = 4'b0000; #1 $display("%0d wide=%b", $time, wide);
    a = 4'b1001; b = 4'b0111; #1 $display("%0d wide=%b", $time, wide);
    #1 $finish(0);
  end
endmodule
