-- Labels of labelled concurrent statements are declared first, before the declarative part.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 label p1 process
-- CHECK-NEXT: 1 label b1 block
-- CHECK-NEXT: 2 label c1 statement
-- CHECK-NEXT: 3 label u1 statement
-- CHECK-NEXT: 4 label g1 generate
-- CHECK-NEXT: 5 label g2 generate
-- CHECK-NEXT: 6 signal s : (subtype bit)
-- CHECK-NEXT: process p1
-- CHECK-NEXT: block b1
-- CHECK-NEXT: for-generate g1
-- CHECK-NEXT: 0 parameter i in (to 0 1)
-- CHECK-NEXT: alternative [1 of if-generate g2]
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  p1 : process begin wait; end process;
  b1 : block begin end block;
  s <= '1';
  c1 : s <= '0';
  u1 : entity work.e;
  g1 : for i in 0 to 1 generate end generate;
  g2 : if true generate end generate;
end architecture;
