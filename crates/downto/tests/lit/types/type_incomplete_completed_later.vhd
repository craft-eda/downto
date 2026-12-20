-- An incomplete type declaration is completed by the full declaration of
-- the same name in the same region (LRM 5.4.2); an access type may
-- designate it before the completion.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.cell[1] : incomplete, completed by work.p.cell[2]
-- CHECK-NEXT: type work.p.cell_ptr : access work.p.cell[1] (base work.p.cell[2])
-- CHECK-NEXT: implicit "=" [work.p.cell_ptr, work.p.cell_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.cell_ptr, work.p.cell_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.cell_ptr]
-- CHECK-NEXT: type work.p.cell[2] : record (value, next_cell)
-- CHECK-NEXT: implicit "=" [work.p.cell[2], work.p.cell[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.cell[2], work.p.cell[2] return std.standard.boolean]
-- CHECK-NEXT: field work.p.cell[2].value : std.standard.integer
-- CHECK-NEXT: field work.p.cell[2].next_cell : work.p.cell_ptr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type cell;
  type cell_ptr is access cell;
  type cell is record
    value : integer;
    next_cell : cell_ptr;
  end record;
end;
