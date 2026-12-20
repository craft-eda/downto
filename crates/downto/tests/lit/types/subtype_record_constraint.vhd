-- A record constraint constrains named elements (LRM 5.3.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.rec : record (a, b)
-- CHECK-NEXT: implicit "=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: field work.p.rec.a : std.standard.bit_vector
-- CHECK-NEXT: field work.p.rec.b : std.standard.string
-- CHECK-NEXT: subtype work.p.fixed : work.p.rec(a(3 downto 0), b(1 to 8))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : bit_vector;
    b : string;
  end record;
  subtype fixed is rec(a(3 downto 0), b(1 to 8));
end;
