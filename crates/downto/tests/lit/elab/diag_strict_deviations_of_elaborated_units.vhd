-- Under --strict, elaboration reports every deviation of the units it
-- elaborates as an error, as the earlier stages do (DT0900, DT0902,
-- DT0906); the hierarchy is the same as by default.
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(rtl)
-- CHECK-NEXT:     generic w : natural = 2
-- CHECK-NEXT:     constant c : m(0 to 1)(0 to 1) = ("01" (0 to 1), "10" (0 to 1)) (0 to 1)
-- CHECK-NEXT:     constant d : bit_vector(0 to 3) = "0000" (0 to 3)
-- CHECK-NEXT:     constant k : integer = 42
-- CHECK-NEXT: t.vhd:81..85: error[DT0902]: the default expression of an interface object is not static, as seed is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:444..454: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NEXT: t.vhd:456..466: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NEXT: t.vhd:507..522: error[DT0906]: an aggregate with others enclosed in parentheses is in no context that determines its index range: LRM 9.3.3.3 names the aggregate itself, not an expression around it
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
