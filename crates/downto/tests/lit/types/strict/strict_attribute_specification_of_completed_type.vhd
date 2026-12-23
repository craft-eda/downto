-- Under --strict an attribute specification of a type declared by an
-- incomplete type declaration after its full declaration is accepted, and
-- decorates the one type once (LRM 5.4.2, 7.2).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type cell;
  type link is access cell;
  type cell is record
    value : integer;
    succ : link;
  end record;
  attribute size : integer;
  attribute size of cell : type is 8;
end;
