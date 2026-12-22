-- By default an alias of a type declared by an incomplete type declaration,
-- before its full declaration, is accepted (DT0910 of the strict mode
-- table; LRM 5.4.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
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
