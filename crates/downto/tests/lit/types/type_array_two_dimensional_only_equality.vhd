-- A multidimensional array type has equality and inequality only
-- (LRM 9.2.3); concatenation and ordering need one dimension.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.grid : array (std.standard.natural (base std.standard.integer) range <>, std.standard.natural (base std.standard.integer) range <>) of std.standard.bit
-- CHECK-NEXT: implicit "=" [work.p.grid, work.p.grid return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.grid, work.p.grid return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type grid is array (natural range <>, natural range <>) of bit;
end;
