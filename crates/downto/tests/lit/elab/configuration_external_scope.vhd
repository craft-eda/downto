-- The scope and visibility of the declarations and use clauses at the end
-- of the declarative part of top(rtl) extend to the configuration items
-- of its block configuration, except to block configurations of external
-- blocks (LRM 3.4.2). The block configuration of mid, implicit within the
-- explicit component configuration of m2 and within the implicit one of
-- m (3.4.3), is such a block configuration. So the use clause of top(rtl)
-- does not reach the absent binding indication of x: rules a and b of
-- 7.3.3 find no entity, there is no c in work for rule c, and x is unbound
-- under both, as when elaborating the entity. The block configuration of
-- the block statement b configures an internal block, so the extension
-- holds there (3.4.2, 12.2), and y binds to lib2.c by rule b.
-- RUN: downto elab --top work.cfg lib2=lib2.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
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
