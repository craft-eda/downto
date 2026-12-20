-- --unit keeps the units of one library and primary name, secondary units included.
-- RUN: downto hir --unit WORK.P a.vhd | FileCheck %s
-- CHECK: work.p package a.vhd
-- CHECK-NEXT: work.p package body a.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: a.vhd
package p is
end;
package body p is
end;
entity e is
end;
architecture rtl of e is
begin
end;
