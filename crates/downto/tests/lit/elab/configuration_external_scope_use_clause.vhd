-- The architecture top(rtl) declares a package pk whose constant kt is 3;
-- the library holds a package pk whose kt is 5. The context of the configuration
-- declaration has use work.pk, so in the block configuration of the
-- external block mid the prefix of use pk.all denotes work.pk, and the
-- package of top(rtl) is not visible there (LRM 3.4.2, 12.2, 12.3). The
-- actual kt is then work.pk.kt and w is 5.
-- RUN: downto elab --top work.cua lib2=lib2.vhd d.vhd cua.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cua]
-- CHECK-NEXT:   constant et : integer = 4
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 5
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
-- FILE: cua.vhd
library lib2;
use work.pk;
configuration cua of top is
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
