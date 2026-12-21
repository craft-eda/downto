-- A signature after an attribute prefix needs a subprogram or
-- enumeration literal (LRM 8.6); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..40 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 67..97 k [return integer]'simple_name : error
-- CHECK-NEXT: t.vhd:67..97: error[DT0330]: a signature follows constant k, which is no subprogram or enumeration literal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer := 1;
  constant n : string := k [return integer]'simple_name;
end;
