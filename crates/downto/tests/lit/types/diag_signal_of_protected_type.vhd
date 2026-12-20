-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: signal work.e(a).s : work.p.pt
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: type work.p.pt : protected
-- CHECK-NEXT: procedure work.p.pt.inc : []
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: procedure work.p(body).pt.inc : []
-- CHECK-NEXT: t.vhd:245..254: error[DT0311]: a signal cannot be of protected type pt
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
entity e is end;
architecture a of e is
  signal s : work.p.pt;
begin
end;
