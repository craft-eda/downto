-- A signal cannot be of an access, file or protected type, nor contain an
-- access subelement (LRM 6.4.2.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.e(a).ip, work.e(a).ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).ip, work.e(a).ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.e(a).ip]
-- CHECK-NEXT: signal work.e(a).s : work.e(a).ip
-- CHECK-NEXT: t.vhd:82..84: error[DT0311]: a signal cannot be of access type ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type ip is access integer;
  signal s : ip;
begin
end;
