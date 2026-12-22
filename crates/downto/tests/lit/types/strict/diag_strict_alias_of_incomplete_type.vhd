-- Under --strict, an alias whose name denotes a type declared by an incomplete
-- type declaration, before the end of its full declaration, is DT0910: the
-- only use of such a name the text allows there is as the type mark of the
-- designated subtype of an access type (LRM 5.4.2).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:44..48: error[DT0910]: type cell is incomplete here: before its full declaration it may only be the designated type of an access type, not the name an alias denotes (LRM 5.4.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type cell;
  alias cell_t is cell;
  type link is access cell_t;
  type cell is record
    value : integer;
    succ : link;
  end record;
end;
