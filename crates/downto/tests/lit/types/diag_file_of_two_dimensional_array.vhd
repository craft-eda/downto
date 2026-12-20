-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.grid : array (0 to 1 : std.standard.integer, 0 to 1 : std.standard.integer) of std.standard.bit
-- CHECK-NEXT: implicit "=" [work.p.grid, work.p.grid return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.grid, work.p.grid return std.standard.boolean]
-- CHECK-NEXT: type work.p.f : file of work.p.grid
-- CHECK-NEXT: implicit file_open [work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_open [std.standard.file_open_status, work.p.f, std.standard.string, std.standard.file_open_kind]
-- CHECK-NEXT: implicit file_close [work.p.f]
-- CHECK-NEXT: implicit read [work.p.f, work.p.grid]
-- CHECK-NEXT: implicit write [work.p.f, work.p.grid]
-- CHECK-NEXT: implicit flush [work.p.f]
-- CHECK-NEXT: implicit endfile [work.p.f return std.standard.boolean]
-- CHECK-NEXT: t.vhd:79..83: error[DT0308]: a file type cannot hold values of the multidimensional array type grid
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type grid is array (0 to 1, 0 to 1) of bit;
  type f is file of grid;
end;
