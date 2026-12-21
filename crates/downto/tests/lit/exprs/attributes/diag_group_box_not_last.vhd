-- Only the last entity class entry of a group template has a box
-- (LRM 6.9). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: t.vhd:21..24: error[DT0332]: only the last entity class entry of a group template can have a box
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  group bad is (signal <>, label);
end;
