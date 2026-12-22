-- At x, the use clause in the context of the configuration declaration
-- makes lib2.c potentially visible (LRM 12.2), and the use clause in the
-- context of mid makes lib3.c potentially visible, as the declarations of
-- mid are visible in its own block configuration (3.4.2). The two are
-- homographs from use clauses, so neither is directly visible, with or
-- without the component (12.4), and rules a and b of 7.3.3 find nothing.
-- Rule c binds x to c in work, the library of the unit declaring the
-- component.
-- RUN: downto elab --top work.cfg lib2=lib2.vhd lib3=lib3.vhd hg.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: work.c(w) [component c]
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
end entity;
architecture x of c is
begin
end architecture;
-- FILE: lib3.vhd
entity c is
end entity;

architecture y of c is
begin
end architecture;
-- FILE: hg.vhd
entity c is
end entity;

architecture w of c is
begin
end architecture;

library lib3;
use lib3.all;
entity mid is
end entity;

architecture rtl of mid is
  component c is
  end component;
begin
  x : c;
end architecture;

entity top is
end entity;

architecture rtl of top is
  component mid is
  end component;
begin
  m : mid;
end architecture;

library lib2;
use lib2.all;
configuration cfg of top is
  for rtl
  end for;
end configuration;
