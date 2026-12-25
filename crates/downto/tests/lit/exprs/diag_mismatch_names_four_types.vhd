-- A mismatch names up to four types an expression can have, and shows the
-- declaration of each (LRM 12.5); of more it names three and counts the
-- others.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:211..212: error[DT0302]: expression of type t1, t2, t3 or t4 where type boolean is required
-- CHECK-NEXT: t.vhd:20..22: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:39..41: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:58..60: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:77..79: note: type of the expression declared here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t1 is (l1);
  type t2 is (l2);
  type t3 is (l3);
  type t4 is (l4);
  function f return t1;
  function f return t2;
  function f return t3;
  function f return t4;
  constant c : boolean := f;
end package;
