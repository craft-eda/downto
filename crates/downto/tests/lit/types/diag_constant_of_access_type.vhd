-- A constant cannot be of an access type or contain one (LRM 6.4.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.ip]
-- CHECK-NEXT: constant work.p.c : work.p.ip
-- CHECK-NEXT: t.vhd:57..59: error[DT0311]: a constant cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  constant c : ip := null;
end;
