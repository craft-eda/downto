-- Under --strict, an attribute specification whose entity designator names
-- a type declared by an incomplete type declaration, before the end of its
-- full declaration, is the deviation DT0917: the only use of such a name
-- the text allows there is as the type mark of the designated subtype of
-- an access type (LRM 5.4.2, 7.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:66..70: error[DT0917]: type cell is incomplete here: before its full declaration it may only be the designated type of an access type, not an entity designator of an attribute specification (LRM 5.4.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type cell;
  attribute size : integer;
  attribute size of cell : type is 8;
  type link is access cell;
  type cell is record
    value : integer;
    succ : link;
  end record;
end;
