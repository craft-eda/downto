-- The prefix of 'BASE is a type or subtype (LRM 16.2.2); both reference
-- tools reject an object.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..40 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 68..79 n'base'high : error
-- CHECK-NEXT: t.vhd:68..79: error[DT0330]: the prefix of 'base must be a type or subtype
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant n : integer := 3;
  constant c : integer := n'base'high;
end;
