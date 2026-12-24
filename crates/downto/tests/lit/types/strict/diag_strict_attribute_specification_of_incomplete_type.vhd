-- Under --strict, an attribute specification whose entity designator names
-- an incomplete type, before the end of its
-- full declaration, is the deviation DT0910: the only use of such a name
-- the text allows there is as the type mark of the designated subtype of
-- an access type (LRM 5.4.2, 7.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:66..70: error[DT0910]: type node is incomplete here: before its full declaration it may only be the designated type of an access type, not an entity designator of an attribute specification (LRM 5.4.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type node;
  attribute size : integer;
  attribute size of node : type is 8;
  type hook is access node;
  type node is record
    count : integer;
    rest : hook;
  end record;
end;
