-- Elaboration reports the deviations of the units it elaborates with the
-- severity of the mode, as the earlier stages do: by default the nested
-- positional aggregate (DT0900) and the parenthesised others aggregate
-- (DT0906) are silent and the non-static default (DT0902) is a warning.
-- The hierarchy is the same in both modes.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(rtl)
-- CHECK-NEXT:     generic w : natural = 2
-- CHECK-NEXT:     constant c : m(0 to 1)(0 to 1) = ("01" (0 to 1), "10" (0 to 1)) (0 to 1)
-- CHECK-NEXT:     constant d : bit_vector(0 to 3) = "0000" (0 to 3)
-- CHECK-NEXT:     constant k : integer = 42
-- CHECK-NEXT: t.vhd:81..85: warning[DT0902]: the default expression of an interface object is not static, as seed is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  impure function seed return integer;
  function h (n : integer := seed) return integer;
end;
package body p is
  impure function seed return integer is begin return 21; end;
  function h (n : integer := seed) return integer is begin return 2 * n; end;
end;
use work.p.all;
entity leaf is
  generic (w : natural := 1);
end entity;
architecture rtl of leaf is
  type m is array (0 to 1) of bit_vector(0 to 1);
  constant c : m := (('0', '1'), ('1', '0'));
  constant d : bit_vector(0 to 3) := ((others => '0'));
  constant k : integer := h;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf generic map (w => 2);
end architecture;
