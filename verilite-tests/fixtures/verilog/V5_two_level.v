// V5：两层嵌套，顶层实例化两个子模块，clk 自顶层穿透到叶子。
// 覆盖点（需求 §9.1.2）：层次保留、子模块 `clk` 端口按用法推断为 Clock 边界（FR-VF-11）、
// 参数化实例 `#(.W(2))`。

module v5_and2(input [1:0] a, output [1:0] y);
  assign y[0] = a[0] & a[1];
  assign y[1] = a[1] ^ 1'b1;
endmodule

module v5_reg_slice #(parameter W = 2)(input clk, input [W-1:0] d, output reg [W-1:0] q);
  always @(posedge clk) q <= d;
endmodule

module v5_top(input clk, input [1:0] din, output [1:0] dout);
  wire [1:0] mid;

  v5_and2 u_and (.a(din), .y(mid));
  v5_reg_slice #(.W(2)) u_slice (.clk(clk), .d(mid), .q(dout));
endmodule
