-- The default of a parameter is evaluated where the subprogram is declared
-- (LRM 6.5.6.2), in another arena than the call that takes it. A failure
-- there is reported at the call, with a note at the default (`a`), as for
-- a failure inside the body (`b`); a default in the arena of the call is
-- reported where it is (`d`). A call of `e2` in its own package, whose
-- body is in the package body, stays DT0413 (`c`, LRM 14.4.2.1).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.z = 0
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   constant work.q.a : error
-- CHECK-NEXT: work.q package body t.vhd
-- CHECK-NEXT:   constant work.q(body).b : error
-- CHECK-NEXT: work.r package t.vhd
-- CHECK-NEXT:   constant work.r.c : error
-- CHECK-NEXT: work.r package body t.vhd
-- CHECK-NEXT: work.t entity t.vhd
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT:   constant work.t(a).d : error
-- CHECK-NEXT: t.vhd:448..456: error[DT0402]: division by zero, in the call of f
-- CHECK-NEXT: t.vhd:70..76: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:624..625: error[DT0402]: division by zero, in the call of h
-- CHECK-NEXT: t.vhd:170..175: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:726..728: error[DT0413]: e2 is called before its body is elaborated: the body is in the body of the package being elaborated
-- CHECK-NEXT: t.vhd:994..1006: error[DT0402]: division by zero
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant z : integer := 0;
  function f(x : integer := 10 / z) return integer;
  function g return integer;
  procedure pr(x : out integer; y : integer := 1 / z);
end;
package body p is
  function f(x : integer := 10 / z) return integer is begin return x; end;
  function g return integer is begin return 1; end;
  procedure pr(x : out integer; y : integer := 1 / z) is begin x := y; end;
end;
package q is
  constant a : integer := work.p.f;
  function h return integer;
end;
package body q is
  function h return integer is variable v : integer; begin work.p.pr(v); return v; end;
  constant b : integer := h;
end;
package r is
  function e2(x : integer := work.p.g) return integer;
  constant c : integer := e2;
end;
package body r is
  function e2(x : integer := work.p.g) return integer is begin return x; end;
end;
entity t is
  generic (G : integer := 1 / work.p.z);
end;
architecture a of t is
  type rec is record a : integer; end record;
  function mk(x : rec := (a => 5 / work.p.z)) return integer is begin return x.a; end;
  constant d : integer := mk;
begin end;
