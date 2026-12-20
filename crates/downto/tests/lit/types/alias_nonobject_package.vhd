-- An alias of a design unit is a nonobject alias that has no type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.other : other
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is
end;
package p is
  alias other is work.q;
end;
