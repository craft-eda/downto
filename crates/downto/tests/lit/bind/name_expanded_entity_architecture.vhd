-- Within an architecture, the entity name and the architecture name denote
-- enclosing constructs, so e.p and a.s are expanded names of the port and
-- the signal declared immediately within them (LRM 8.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..30 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 63..64 e -> work.e@entity
-- CHECK-NEXT: 81..84 bit -> std.standard.bit@type
-- CHECK-NEXT: 94..95 s -> work.e(a).s@signal
-- CHECK-NEXT: 99..100 e -> work.e@entity
-- CHECK-NEXT: 101..102 p -> work.e.p@port
-- CHECK-NEXT: 106..107 s -> work.e(a).s@signal
-- CHECK-NEXT: 111..112 a -> work.e(a)@architecture
-- CHECK-NEXT: 113..114 s -> work.e(a).s@signal
-- FILE: e.vhd
entity e is
  port (p : in bit);
end entity;
architecture a of e is
  signal s : bit;
begin
  s <= e.p;
  s <= a.s;
end architecture;
