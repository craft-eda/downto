-- The name in an instantiated unit after the reserved word component shall
-- denote a component (LRM 11.7.1); a signal is the wrong kind.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 87..88 s -> work.e(a).s@signal
-- CHECK-NEXT: e.vhd:87..88: error[DT0218]: s denotes signal s, not a component
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  u : component s;
end architecture;
