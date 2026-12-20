-- A package or subprogram whose header has a generic map is marked
-- [mapped] in the item tree; one with only a generic clause is not.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.mp package p.vhd [mapped]
-- CHECK-NEXT: generic map ((=> n 4))
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant n in : (subtype natural) [mark natural]
-- CHECK-NEXT: work.outer package p.vhd
-- CHECK-NEXT: 0 package inner generic generic map ((=> m 2)) [mapped]
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant m in : (subtype natural) [mark natural]
-- CHECK-NEXT: 1 package plain generic
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant m in : (subtype natural) [mark natural]
-- CHECK-NEXT: 2 function g generic generic map ((=> t bit)) return t [mark t] [mapped]
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 type t
-- CHECK-NEXT: 1 implicit t
-- CHECK-NEXT: 1 parameters
-- CHECK-NEXT: 0 constant x in : (subtype t) [mark t]
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package mp is
  generic (n : natural);
  generic map (n => 4);
end package;
package outer is
  package inner is
    generic (m : natural);
    generic map (m => 2);
  end package;
  package plain is
    generic (m : natural);
  end package;
  function g generic (type t) generic map (t => bit) parameter (x : t) return t;
end package;
