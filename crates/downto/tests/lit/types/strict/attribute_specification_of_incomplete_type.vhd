-- By default an attribute specification may decorate a type declared by
-- an incomplete type declaration before its full declaration, as NVC 1.23.1
-- and GHDL 6.1.0 accept; under --strict it is DT0917 (LRM 5.4.2, 7.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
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
