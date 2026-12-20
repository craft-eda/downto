-- Each element declaration of a record is typed by its subtype indication,
-- with constraints kept as written (LRM 5.3.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: field work.p.rec.a : std.standard.integer range 0 to 7
-- CHECK: field work.p.rec.b : std.standard.bit_vector(3 downto 0)
-- CHECK: field work.p.rec.c : std.standard.string
-- FILE: t.vhd
package p is
  type rec is record
    a : integer range 0 to 7;
    b : bit_vector(3 downto 0);
    c : string;
  end record;
end;
