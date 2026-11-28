`timescale 1ns/1ns

module v1_half_adder_tb;
  reg a;
  reg b;
  wire co;
  wire so;

  v1_half_adder dut (.a(a), .b(b), .co(co), .so(so));

  initial begin
    a = 0; b = 0; #1 $display("%0d co=%b so=%b", $time, co, so);
    a = 0; b = 1; #1 $display("%0d co=%b so=%b", $time, co, so);
    a = 1; b = 0; #1 $display("%0d co=%b so=%b", $time, co, so);
    a = 1; b = 1; #1 $display("%0d co=%b so=%b", $time, co, so);
    #1 $finish(0);
  end
endmodule
