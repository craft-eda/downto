-- The design of configuration_external_scope elaborated from the entity:
-- the use clause of top(rtl) does not reach x in mid (LRM 12.2), no rule
-- of 7.3.3 finds an entity, and x is unbound; y in the block statement b
-- binds to lib2.c by rule b. A configuration that names no binding for x
-- gives the same bindings.
-- RUN: downto elab --top work.top lib2=lib2.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: unbound [component c]
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: unbound [component c]
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     y: lib2.c(x) [component c]
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
end entity;
architecture x of c is
begin
end architecture;
-- FILE: t.vhd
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

library lib2;
use lib2.all;
architecture rtl of top is
  component mid is
  end component;
  component c is
  end component;
begin
  m : mid;
  m2 : mid;
  b : block
  begin
    y : c;
  end block;
end architecture;

configuration cfg of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
    end for;
    for b
    end for;
  end for;
end configuration;

configuration cfg2 of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
      end for;
    end for;
  end for;
end configuration;

configuration cfg3 of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x);
        end for;
      end for;
    end for;
  end for;
end configuration;
