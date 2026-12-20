-- Ports and generics follow the rules of signals and constants.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: port work.e.x : work.p.ip
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: type work.p.ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ip, work.p.ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.ip]
-- CHECK-NEXT: t.vhd:90..92: error[DT0311]: a signal cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
end;
use work.p.all;
entity e is
  port (x : in ip);
end;
