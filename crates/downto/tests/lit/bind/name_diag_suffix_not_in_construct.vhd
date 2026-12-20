-- The suffix of an expanded name with an enclosing construct as prefix
-- shall be declared immediately within that construct (LRM 8.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 27..30 bit -> std.standard.bit@type
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 63..64 e -> work.e@entity
-- CHECK-NEXT: 81..84 bit -> std.standard.bit@type
-- CHECK-NEXT: 94..95 s -> work.e(a).s@signal
-- CHECK-NEXT: 99..100 e -> work.e@entity
-- CHECK-NEXT: 101..102 q -> unresolved
-- CHECK-NEXT: 106..107 s -> work.e(a).s@signal
-- CHECK-NEXT: 111..112 a -> work.e(a)@architecture
-- CHECK-NEXT: 113..115 zz -> unresolved
-- CHECK-NEXT: 152..155 bit -> std.standard.bit@type
-- CHECK-NEXT: 169..170 v -> work.e(a).pr.v@variable
-- CHECK-NEXT: 174..176 pr -> work.e(a).pr@label
-- CHECK-NEXT: 177..178 w -> unresolved
-- CHECK-NEXT: e.vhd:101..102: error[DT0214]: q is not declared in entity work.e
-- CHECK-NEXT: e.vhd:113..115: error[DT0214]: zz is not declared in architecture work.e(a)
-- CHECK-NEXT: e.vhd:177..178: error[DT0214]: w is not declared in label pr
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
  port (p : in bit);
end entity;
architecture a of e is
  signal s : bit;
begin
  s <= e.q;
  s <= a.zz;
  pr : process is
    variable v : bit;
  begin
    v := pr.w;
    wait;
  end process;
end architecture;
