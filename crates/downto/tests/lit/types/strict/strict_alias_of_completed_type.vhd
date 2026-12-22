-- Under --strict an alias of a type declared by an incomplete type
-- declaration after its full declaration is accepted (LRM 5.4.2, 6.6.3).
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
  alias cell_t is cell;
  subtype cell_s is cell_t;
end;
