-- Two array types defined through each other by way of an incomplete type
-- form a cycle that no access type breaks (LRM 5.4.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.a[1] : incomplete, completed by work.p.a[2]
-- CHECK-NEXT: type work.p.b : array (0 to 1 : std.standard.integer) of work.p.a[1] (base work.p.a[2])
-- CHECK-NEXT: implicit "=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.a[2] return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.a[2], work.p.b return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.a[2], work.p.a[2] return work.p.b]
-- CHECK-NEXT: type work.p.a[2] : array (0 to 1 : std.standard.integer) of work.p.b
-- CHECK-NEXT: implicit "=" [work.p.a[2], work.p.a[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.a[2], work.p.a[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.a[2], work.p.a[2] return work.p.a[2]]
-- CHECK-NEXT: implicit "&" [work.p.a[2], work.p.b return work.p.a[2]]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.a[2] return work.p.a[2]]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.b return work.p.a[2]]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
