-- The design of configuration_external_scope_context elaborated from the
-- entity: no use clause reaches x (LRM 12.2), no rule of 7.3.3 finds an
-- entity, and x is unbound. Here the configuration changes the default
-- binding of an instance below the root.
-- RUN: downto elab --top work.top lib2=lib2.vhd ctx.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: unbound [component c]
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
