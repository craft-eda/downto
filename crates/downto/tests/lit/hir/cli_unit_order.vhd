-- Units sort by library and primary name, then secondary units, whatever the file order.
-- RUN: downto hir z.vhd y.vhd | FileCheck %s
-- CHECK: work.e entity y.vhd
-- CHECK-NEXT: work.e(rtl) architecture z.vhd
-- CHECK-NEXT: work.p package y.vhd
-- CHECK-NEXT: work.p package body z.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: z.vhd
architecture rtl of e is
begin
end;
package body p is
end;
-- FILE: y.vhd
entity e is
end;
package p is
end;
