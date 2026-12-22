-- The text gives f a candidate in the block configuration of the external
-- block mid, pk2.f of an integer parameter (LRM 3.4.2, 12.2, 12.3), so the
-- overloads of top(rtl) are not candidates there, also not its function f
-- of a boolean parameter. No visible f accepts f(true), which is an error
-- in both modes (DT0315), and w has no value.
-- RUN: not downto elab --top work.cfb lib2=lib2.vhd pk.vhd cfb.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfb]
-- CHECK-NEXT:   constant kt : integer = 3
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : ?
-- CHECK-NEXT: cfb.vhd:200..207: error[DT0315]: no visible function f accepts boolean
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
-- FILE: cfb.vhd
library lib2;
use work.pk2.all;
configuration cfb of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => f(true));
        end for;
      end for;
    end for;
  end for;
end configuration;
