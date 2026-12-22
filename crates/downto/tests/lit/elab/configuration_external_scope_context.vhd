-- The use clause sits in the context of the configuration declaration,
-- not of the configured architecture. Its scope is the configuration
-- declaration (LRM 12.2), which holds the implicit block configuration of
-- mid within the implicit component configuration of m (3.4.3); the
-- exception of 3.4.2 concerns the declarations of the configured block
-- only. So lib2.c is potentially visible at x, the component c of mid
-- hides it, and rule b of 7.3.3 binds x to lib2.c.
-- RUN: downto elab --top work.cfg lib2=lib2.vhd ctx.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
end entity;
architecture x of c is
begin
end architecture;
-- FILE: ctx.vhd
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
