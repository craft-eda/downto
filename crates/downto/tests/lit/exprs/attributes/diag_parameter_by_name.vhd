-- Predefined attribute functions have no named formals (LRM 16.2.1);
-- both reference tools reject named association.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 38..59 integer'image(x => 3) : error
-- CHECK-NEXT: 38..51 integer'image : error
-- CHECK-NEXT: 57..58 3 : universal_integer
-- CHECK-NEXT: t.vhd:38..51: error[DT0330]: the parameter of attribute 'image cannot be associated by name
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : string := integer'image(x => 3);
end;
