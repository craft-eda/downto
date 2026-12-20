-- Interface types get implicit operations; interface subprograms may default to a box or a name.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 type t
-- CHECK-NEXT: 1 implicit t
-- CHECK-NEXT: 2 function "=" return boolean is <>
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant l in : (subtype t)
-- CHECK-NEXT: 1 constant r in : (subtype t)
-- CHECK-NEXT: 3 procedure show is work.io.print
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype t)
-- CHECK-NEXT: 4 function f return t
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  generic (
    type t;
    function "=" (l, r : t) return boolean is <>;
    procedure show (x : t) is work.io.print;
    function f return t
  );
end package;
