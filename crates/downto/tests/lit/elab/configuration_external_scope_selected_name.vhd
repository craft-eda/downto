-- The architecture top(rtl) declares a package pk whose constant kt is 3;
-- the library holds a package pk whose kt is 5. With use work.pk in the context of the
-- configuration declaration, the actual pk.kt in the block configuration of
-- mid denotes work.pk.kt (LRM 3.4.2, 12.2, 12.3), as use pk.all does in
-- configuration_external_scope_use_clause, and w is 5.
-- RUN: downto elab --top work.cus lib2=lib2.vhd d.vhd cus.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cus]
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
-- FILE: cus.vhd
library lib2;
use work.pk;
configuration cus of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => pk.kt);
        end for;
      end for;
    end for;
  end for;
end configuration;
