-- The signature must match the profile of one of the denoted subprograms.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.f.x : std.standard.integer
-- CHECK-NEXT: alias work.p.g : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:68..69: error[DT0313]: no visible subprogram or literal f matches the signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f(x : integer) return integer;
  alias g is f [bit return bit];
end;
