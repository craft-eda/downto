-- The related sites of a mismatch are those of the types its message
-- names, so an expression with many possible types gives a short report:
-- three of the six types that a call of f can have (LRM 12.5).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:297..298: error[DT0302]: expression of type t1, t2, t3 or 3 other types where type boolean is required
-- CHECK-NEXT: t.vhd:20..22: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:39..41: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:58..60: note: type of the expression declared here
-- CHECK-NOT: note:
-- FILE: t.vhd
package p is
  type t1 is (l1);
  type t2 is (l2);
  type t3 is (l3);
  type t4 is (l4);
  type t5 is (l5);
  type t6 is (l6);
  function f return t1;
  function f return t2;
  function f return t3;
  function f return t4;
  function f return t5;
  function f return t6;
  constant c : boolean := f;
end package;
