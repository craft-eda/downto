-- The function f is declared twice in top(rtl) and once in pk2, which the
-- use clause of the configuration declaration makes visible. In the block
-- configuration of the external block mid only pk2.f is visible (LRM
-- 3.4.2, 12.2, 12.3), so the call f(1) calls it and w is 51.
-- RUN: downto elab --top work.cff lib2=lib2.vhd pk.vhd cff.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cff]
-- CHECK-NEXT:   constant kt : integer = 3
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 51
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
  generic (w : integer := 0);
end entity;

architecture x of c is
begin
end architecture;
-- FILE: pk.vhd
package pk2 is
  constant kt : integer := 5;
  function f (a : integer) return integer;
end package;

package body pk2 is
  function f (a : integer) return integer is
  begin
    return a + 50;
  end function;
end package body;

package pk3 is
  constant kt : integer := 7;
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
end entity;

library lib2;
architecture rtl of top is
  constant kt : integer := 3;
  function f (a : integer) return integer is
  begin
    return a + 30;
  end function;
  function f (a : boolean) return integer is
  begin
    return 40;
  end function;
  component mid is
  end component;
begin
  m2 : mid;
end architecture;
-- FILE: cff.vhd
library lib2;
use work.pk2.all;
configuration cff of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => f(1));
        end for;
      end for;
    end for;
  end for;
end configuration;
