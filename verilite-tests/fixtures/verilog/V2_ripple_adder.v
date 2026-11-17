// V2：4 位行波进位加法器。
// 覆盖点（需求 §9.1.2）：层次实例化、位选、4 位接到 8 位的隐式宽度扩展（FR-VF-10 插 Resize）。

module v2_full_adder(a, b, cin, sum, cout);
  input a;
  input b;
  input cin;
  output sum;
  output cout;

  assign sum = a ^ b ^ cin;
  assign cout = (a & b) | (cin & (a ^ b));
endmodule

module v2_ripple4(a, b, cin, sum, cout);
  input [3:0] a;
  input [3:0] b;
  input cin;
  output [3:0] sum;
  output cout;
  wire [3:0] carry;

  v2_full_adder u_fa0 (.a(a[0]), .b(b[0]), .cin(cin), .sum(sum[0]), .cout(carry[0]));
  v2_full_adder u_fa1 (.a(a[1]), .b(b[1]), .cin(carry[0]), .sum(sum[1]), .cout(carry[1]));
  v2_full_adder u_fa2 (.a(a[2]), .b(b[2]), .cin(carry[1]), .sum(sum[2]), .cout(carry[2]));
  v2_full_adder u_fa3 (.a(a[3]), .b(b[3]), .cin(carry[2]), .sum(sum[3]), .cout(cout));
endmodule

module v2_width_top(a, b, wide);
  input [3:0] a;
  input [3:0] b;
  output [7:0] wide;
  wire [3:0] sum;
  wire cout;

  v2_ripple4 u_add (.a(a), .b(b), .cin(1'b0), .sum(sum), .cout(cout));

  // 4 位接到 8 位端口：导入侧按 FR-VF-10 判方向插入 Resize(ZeroExtend)。
  assign wide[7:0] = sum;
endmodule
