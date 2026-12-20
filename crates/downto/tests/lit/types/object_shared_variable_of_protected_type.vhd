-- A shared variable must be of a protected type (LRM 6.4.2.4).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: variable work.e(a).c : work.p.counter
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: type work.p.counter : protected
-- CHECK-NEXT: procedure work.p.counter.inc : []
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: variable work.p(body).counter.n : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: procedure work.p(body).counter.inc : []
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counter is protected
    procedure inc;
  end protected;
end;
package body p is
  type counter is protected body
    variable n : natural := 0;
    procedure inc is begin n := n + 1; end procedure;
  end protected body;
end;
entity e is end;
architecture a of e is
  shared variable c : work.p.counter;
begin
end;
