-- The design of configuration_external_scope_homograph elaborated from
-- the entity: only the use clause of mid reaches x (LRM 12.2), so rule b
-- of 7.3.3 binds x to lib3.c.
-- RUN: downto elab --top work.top lib2=lib2.vhd lib3=lib3.vhd hg.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib3.c(y) [component c]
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
