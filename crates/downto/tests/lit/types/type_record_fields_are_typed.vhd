-- Each element declaration of a record is typed by its subtype indication,
-- with constraints kept as written (LRM 5.3.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.rec : record (a, b, c)
-- CHECK-NEXT: implicit "=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.rec, work.p.rec return std.standard.boolean]
-- CHECK-NEXT: field work.p.rec.a : std.standard.integer range 0 to 7
-- CHECK-NEXT: field work.p.rec.b : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: field work.p.rec.c : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record
    a : integer range 0 to 7;
    b : bit_vector(3 downto 0);
    c : string;
  end record;
end;
