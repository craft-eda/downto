-- The entity aspect lib2.c(x) in the explicit block configuration of mid
-- names a library that only the context of top(rtl) makes visible, and
-- that visibility does not extend into the block configuration of an
-- external block (LRM 3.4.2, 12.2, 12.3). The name is accepted by default
-- as the deviation DT0908 and binds x under m2; under m, with no item, x
-- is unbound (7.3.3).
-- RUN: downto elab --top work.cfg3 lib2=lib2.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg3]
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: unbound [component c]
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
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
