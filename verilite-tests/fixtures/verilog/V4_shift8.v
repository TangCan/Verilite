// V4：8 位移位寄存器。
// 覆盖点（需求 §9.1.2）：`always @(posedge clk)` 内的同步复位 `if / else`、一级拼接、
// root 的 `rst` 端口自动识别为 Reset（FR-VF-11，默认同步复位）。
// 复位分支常量取声明初值：FR-VF-02 要求两者一致，导入侧按 §4.6.10 归一化为 reset_value = None。

module v4_shift8(clk, rst, din, q);
  input clk;
  input rst;
  input din;
  output [7:0] q;
  reg [7:0] q = 8'b00000000;

  always @(posedge clk)
    if (rst)
      q <= 8'b00000000;
    else
      q <= {q[6:0], din};
endmodule
