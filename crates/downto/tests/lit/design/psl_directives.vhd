-- A PSL directive is a concurrent statement that is not lowered: what it
-- does is unknown, and where it is an error the error says so (DS-8, DS-12,
-- LRM 11.1).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: what the statement does: error, DT0108 at t.vhd:{{[0-9.]+}}: PSL directives are not supported yet
-- CHECK-NEXT: unknown 1: what the statement does: error, DT0108 at t.vhd:{{[0-9.]+}}: PSL directives are not supported yet
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: process held in block 0: PSL directive on unknown 0 at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: process in block 0: PSL directive on unknown 1 at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: q <= a
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0108]: PSL directives are not supported yet
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0108]: PSL directives are not supported yet
-- FILE: t.vhd
entity top is
  port (clk, a, b : in bit);
end entity;
architecture rtl of top is
  signal q : bit;
begin
  held : cover {a; b};
  assert always a -> b;
  q <= a;
end architecture;
