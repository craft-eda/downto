-- A variable may be of a protected type; a record element may not.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).r : record (h)
-- CHECK-NEXT: implicit "=" [work.e(a).r, work.e(a).r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).r, work.e(a).r return std.standard.boolean]
-- CHECK-NEXT: field work.e(a).r.h : work.p.pt
-- CHECK-NEXT: variable work.e(a).process#1.v : work.p.pt
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).pt.inc : []
-- CHECK-NEXT: t.vhd:271..273: error[DT0308]: an element of a composite type cannot be of protected type pt
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pt is protected
    procedure inc;
  end protected;
end;
package body p is
  type pt is protected body
    procedure inc is begin end procedure;
  end protected body;
end;
use work.p.all;
entity e is end;
architecture a of e is
  type r is record h : pt; end record;
begin
  process
    variable v : pt;
  begin
    wait;
  end process;
end;
