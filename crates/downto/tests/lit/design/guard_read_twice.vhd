-- A guarded assignment that reads GUARD in a value is sensitive to it once
-- (DS-8, LRM 10.2, 11.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port en : in type 0, unresolved at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: block 1 g in 0: block guarded by (en = '1') : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: process in block 1: assignment on a, guard, b at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: if guard
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: q <= b
-- FILE: t.vhd
entity top is
  port (en, a, b : in bit);
end entity;
architecture rtl of top is
  signal q : bit;
begin
  g : block (en = '1') is
  begin
    q <= guarded a when guard else b;
  end block;
end architecture;
