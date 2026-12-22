-- The architecture top(rtl) declares a package pk whose constant kt is 3;
-- the library holds a package pk whose kt is 5. Under --strict, the prefix pk of the use clause
-- in the block configuration of mid, which only the package of top(rtl)
-- denotes, is DT0908 (LRM 3.4.2, 12.2, 12.3); the actual kt it makes
-- visible is not reported again, and w is 3.
-- RUN: not downto elab --strict --top work.cna lib2=lib2.vhd d.vhd cna.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cna]
-- CHECK-NEXT:   constant et : integer = 4
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 3
-- CHECK-NEXT: cna.vhd:127..129: error[DT0908]: the declarations visible here give pk no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)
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
-- FILE: cna.vhd
library lib2;
configuration cna of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        use pk.all;
        for x : c
          use entity lib2.c(x) generic map (w => kt);
        end for;
      end for;
    end for;
  end for;
end configuration;
