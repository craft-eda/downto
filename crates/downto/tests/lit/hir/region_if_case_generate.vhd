-- Each generate alternative forms a region named by its alternative label.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant n in : (subtype integer) := 1
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label g1 if-generate
-- CHECK-NEXT: 1 label g2 case-generate
-- CHECK-NEXT: alternative c1
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: alternative c2
-- CHECK-NEXT: alternative c3
-- CHECK-NEXT: alternative w1
-- CHECK-NEXT: 0 signal t : (subtype bit)
-- CHECK-NEXT: alternative
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
  generic (n : integer := 1);
end entity;
architecture a of e is
begin
  g1 : if c1 : n = 1 generate
    signal s : bit;
  begin
  elsif c2 : n = 2 generate
  else c3 : generate
  end generate;
  g2 : case n generate
    when w1 : 1 =>
      signal t : bit;
    begin
    end w1;
    when others =>
  end generate;
end architecture;
