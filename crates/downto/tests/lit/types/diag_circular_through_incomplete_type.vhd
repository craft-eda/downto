-- Two array types defined through each other by way of an incomplete type
-- form a cycle that no access type breaks (LRM 5.4.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.a : incomplete
-- CHECK-NEXT: type work.p.b : array (0 to 1 : std.standard.integer) of work.p.a
-- CHECK-NEXT: implicit "=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.a return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.a, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "&" [work.p.a, work.p.a return work.p.b]
-- CHECK-NEXT: type work.p.a : array (0 to 1 : std.standard.integer) of work.p.b
-- CHECK-NEXT: implicit "=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "&" [work.p.a, work.p.b return work.p.a]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "&" [work.p.b, work.p.b return work.p.a]
-- CHECK-NEXT: t.vhd:53..54: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
end;
