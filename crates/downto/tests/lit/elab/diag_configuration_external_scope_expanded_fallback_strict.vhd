-- Under --strict, the prefix top of the expanded name top.et in the block
-- configuration of the external block mid, which only the visibility of
-- top(rtl) gives a denotation, is DT0908 (LRM 3.4.2, 12.2, 12.3); w is 4.
-- RUN: not downto elab --strict --top work.cet lib2=lib2.vhd d.vhd cet.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cet]
-- CHECK-NEXT:   constant et : integer = 4
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 4
-- CHECK-NEXT: cet.vhd:182..185: error[DT0908]: the declarations visible here give top no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)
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
