-- The operand of a type conversion is typed on its own: 1 + 2 is
-- universal and converts explicitly (LRM 9.3.6). Both reference tools
-- accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..53 integer(1 + 2) : std.standard.integer conversion
-- CHECK-NEXT: 47..52 1 + 2 : universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 47..48 1 : universal_integer
-- CHECK-NEXT: 51..52 2 : universal_integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : integer := integer(1 + 2);
end;
