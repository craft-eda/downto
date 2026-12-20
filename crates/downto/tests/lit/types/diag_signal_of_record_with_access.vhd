-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).ip : access std.standard.integer
-- CHECK-NEXT: implicit "=" [work.e(a).ip, work.e(a).ip return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).ip, work.e(a).ip return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.e(a).ip]
-- CHECK-NEXT: type work.e(a).r : record (v)
-- CHECK-NEXT: implicit "=" [work.e(a).r, work.e(a).r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).r, work.e(a).r return std.standard.boolean]
-- CHECK-NEXT: field work.e(a).r.v : work.e(a).ip
-- CHECK-NEXT: signal work.e(a).s : work.e(a).r
-- CHECK-NEXT: t.vhd:121..122: error[DT0311]: a signal cannot be of type r, which has an access subelement
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type ip is access integer;
  type r is record v : ip; end record;
  signal s : r;
begin
end;
