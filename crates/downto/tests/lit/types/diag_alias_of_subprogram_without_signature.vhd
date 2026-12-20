-- An alias of a subprogram or enumeration literal needs a signature
-- (LRM 6.6.3). Name resolution reports a bare alias (DT0218); one with a
-- subtype indication is left to the type stage (DT0313).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f.x : std.standard.integer
-- CHECK-NEXT: alias work.p.g : untyped (not-a-type)
-- CHECK-NEXT: alias work.p.h : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:63..64: error[DT0218]: alias g of function f needs a signature
-- CHECK-NEXT: t.vhd:94..95: error[DT0313]: an alias of a subprogram needs a signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  alias g is f;
  alias h : integer is f;
end;
