-- An array type prefix of 'LENGTH is constrained (LRM 16.2.3). GHDL
-- rejects it; NVC reports an overflow of the length instead.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 86..96 vec'length : error
-- CHECK-NEXT: t.vhd:86..96: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type vec
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type vec is array (natural range <>) of bit;
  constant c : integer := vec'length;
end;
