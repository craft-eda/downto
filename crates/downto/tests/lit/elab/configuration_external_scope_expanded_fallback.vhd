-- The entity top declares the constant et. In the block configuration of
-- the external block mid the text gives the prefix top of the expanded
-- name top.et no denotation (LRM 3.4.2, 12.2, 12.3), so the deviation
-- DT0908 takes it from top(rtl), and the suffix is selected with the same
-- frames, which hold the entity as an enclosing construct (8.3): w is 4.
-- RUN: downto elab --top work.cet lib2=lib2.vhd d.vhd cet.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cet]
-- CHECK-NEXT:   constant et : integer = 4
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 4
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
  generic (w : integer := 0);
end entity;

architecture x of c is
begin
end architecture;
-- FILE: d.vhd
package pk is
  constant kt : integer := 5;
end package;

entity mid is
end entity;

architecture rtl of mid is
  component c is
    generic (w : integer := 0);
  end component;
begin
  x : c;
end architecture;

entity top is
  constant et : integer := 4;
end entity;

library lib2;
architecture rtl of top is
  package pk is
    constant kt : integer := 3;
  end package;
  component mid is
  end component;
begin
  m2 : mid;
end architecture;
-- FILE: cet.vhd
library lib2;
configuration cet of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => top.et);
        end for;
      end for;
    end for;
  end for;
end configuration;
