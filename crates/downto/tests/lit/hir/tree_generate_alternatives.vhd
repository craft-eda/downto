-- Each generate alternative region records its if or case generate
-- statement, that statement's label and its position among the alternatives.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 constant n in : (subtype integer) := 1 [mark integer]
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label g1 generate
-- CHECK-NEXT: 1 label g2 generate
-- CHECK-NEXT: alternative c1 [1 of if-generate g1]
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: alternative [2 of if-generate g1]
-- CHECK-NEXT: alternative c3 [3 of if-generate g1]
-- CHECK-NEXT: alternative w1 [1 of case-generate g2]
-- CHECK-NEXT: alternative [2 of case-generate g2]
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
  elsif n = 2 generate
  else c3 : generate
  end generate;
  g2 : case n generate
    when w1 : 1 =>
    when others =>
  end generate;
end architecture;
