-- The use clauses of the configuration declaration make pk2.kt and pk3.kt
-- potentially visible in the block configuration of the external block
-- mid. They are homographs, so neither is directly visible (LRM 12.4),
-- and the constant kt of top(rtl) is not visible there (3.4.2): by the
-- text the name kt has no denotation. Only then does the deviation DT0908
-- apply. It keeps the denotation that the visibility of top(rtl) gives,
-- accepted silently by default, so w is 3.
-- RUN: downto elab --top work.cfh lib2=lib2.vhd pk.vhd cfh.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfh]
-- CHECK-NEXT:   constant kt : integer = 3
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : integer = 3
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
-- FILE: cfh.vhd
library lib2;
use work.pk2.all;
use work.pk3.all;
configuration cfh of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => kt);
        end for;
      end for;
    end for;
  end for;
end configuration;
