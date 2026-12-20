-- An incomplete type may only be the designated type of an access type
-- before its completion (LRM 5.4.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t[1] : incomplete, completed by work.p.t[2]
-- CHECK-NEXT: type work.p.arr : array (0 to 1 : std.standard.integer) of work.p.t[1] (base work.p.t[2])
-- CHECK-NEXT: implicit "=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.arr, work.p.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.arr, work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.arr, work.p.t[2] return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.t[2], work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit "&" [work.p.t[2], work.p.t[2] return work.p.arr]
-- CHECK-NEXT: implicit minimum [work.p.arr, work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit maximum [work.p.arr, work.p.arr return work.p.arr]
-- CHECK-NEXT: implicit minimum [work.p.arr return work.p.t[2]]
-- CHECK-NEXT: implicit maximum [work.p.arr return work.p.t[2]]
-- CHECK-NEXT: type work.p.t[2] : enumeration (a, b)
-- CHECK-NEXT: implicit "=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.t[2], work.p.t[2] return work.p.t[2]]
-- CHECK-NEXT: implicit maximum [work.p.t[2], work.p.t[2] return work.p.t[2]]
-- CHECK-NEXT: implicit to_string [work.p.t[2] return std.standard.string]
-- CHECK-NEXT: literal work.p.a : work.p.t[2]
-- CHECK-NEXT: literal work.p.b : work.p.t[2]
-- CHECK-NEXT: t.vhd:55..56: error[DT0306]: type t is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t;
  type arr is array (0 to 1) of t;
  type t is (a, b);
end;
