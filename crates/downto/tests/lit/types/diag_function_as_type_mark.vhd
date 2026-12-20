-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [return std.standard.integer]
-- CHECK-NEXT: constant work.p.c : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:57..58: error[DT0218]: f denotes function f, not a type or subtype
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f return integer;
  constant c : f := 0;
end;
