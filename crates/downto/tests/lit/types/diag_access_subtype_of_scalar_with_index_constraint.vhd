-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.ip]
-- CHECK-NEXT: subtype work.p.t : work.p.ip(0 to 3)
-- CHECK-NEXT: t.vhd:57..59: error[DT0309]: an index constraint on access type ip needs an array designated type, not an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  subtype t is ip(0 to 3);
end;
