// V3：4 位计数器。
// 覆盖点（需求 §9.1.2）：时序、声明初值（FR-VF-09）、单模块导入即 root 且 `clk` 自动识别为 primary 时钟源。

module v3_counter4(input clk, output reg [3:0] q = 4'b0000);
  always @(posedge clk) q <= q + 1;
endmodule
