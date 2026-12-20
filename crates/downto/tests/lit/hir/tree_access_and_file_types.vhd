-- Access, file and incomplete type definitions.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 type cell incomplete
-- CHECK-NEXT: 1 type link access (subtype cell)
-- CHECK-NEXT: 2 implicit link
-- CHECK-NEXT: 3 type cell record
-- CHECK-NEXT: 0 field v : (subtype integer)
-- CHECK-NEXT: 1 field n : (subtype link)
-- CHECK-NEXT: 4 implicit cell
-- CHECK-NEXT: 5 type int_file file of integer
-- CHECK-NEXT: 6 implicit int_file
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  type cell;
  type link is access cell;
  type cell is record v : integer; n : link; end record;
  type int_file is file of integer;
end package;
