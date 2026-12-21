-- A qualified expression is a complete context: 1 + 2 is the INTEGER "+"
-- of converted literals (LRM 9.3.5, 9.3.6). Both reference tools accept
-- it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..54 integer'(1 + 2) : std.standard.integer qualified
-- CHECK-NEXT: 47..54 (1 + 2) : std.standard.integer
-- CHECK-NEXT: 48..53 1 + 2 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 48..49 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 52..53 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : integer := integer'(1 + 2);
end;
