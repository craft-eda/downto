-- Ordering of arrays is defined only for discrete element types
-- (LRM 9.2.3), so an array of REAL has neither the relational ordering nor
-- the binary MINIMUM and MAXIMUM, but keeps the unary reductions.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.samples : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.real
-- CHECK-NEXT: implicit "=" [work.p.samples, work.p.samples return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.samples, work.p.samples return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.samples, work.p.samples return work.p.samples]
-- CHECK-NEXT: implicit "&" [work.p.samples, std.standard.real return work.p.samples]
-- CHECK-NEXT: implicit "&" [std.standard.real, work.p.samples return work.p.samples]
-- CHECK-NEXT: implicit "&" [std.standard.real, std.standard.real return work.p.samples]
-- CHECK-NEXT: implicit minimum [work.p.samples return std.standard.real]
-- CHECK-NEXT: implicit maximum [work.p.samples return std.standard.real]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type samples is array (natural range <>) of real;
end;
