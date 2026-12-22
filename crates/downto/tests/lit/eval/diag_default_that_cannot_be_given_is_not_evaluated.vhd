-- A default expression of an interface object that cannot have one is
-- DT0389 (LRM 6.5.2). It is not evaluated: a call that omits the actual of
-- such a formal is deferred without a further diagnostic, so the division
-- by zero in the default of g is not reported. A default that may be
-- given is evaluated as usual.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: constant work.e(a).c : deferred (typing)
-- CHECK-NEXT: constant work.e(a).c2 : deferred (typing)
-- CHECK-NEXT: constant work.e(a).c3 = 5
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: t.vhd:45..48: error[DT0389]: a signal parameter cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:120..125: error[DT0389]: a signal parameter cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:246..249: error[DT0389]: a signal parameter cannot have a default expression (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:346..351: error[DT0389]: a signal parameter cannot have a default expression (LRM 6.5.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (signal s : bit := '1') return bit;
  function g (constant k : integer; signal s : integer := 1 / 0) return integer;
  function h (k : integer := 5) return integer;
end;
package body p is
  function f (signal s : bit := '1') return bit is begin return '0'; end;
  function g (constant k : integer; signal s : integer := 1 / 0) return integer is begin return k; end;
  function h (k : integer := 5) return integer is begin return k; end;
end;
use work.p.all;
entity e is end;
architecture a of e is
  constant c : bit := f;
  constant c2 : integer := g(3);
  constant c3 : integer := h;
begin
end;
