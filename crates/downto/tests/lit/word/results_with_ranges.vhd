-- A function can return values with different index ranges (LRM 10.13, 5.3.2.1). Where
-- their length is the same and the elements are taken by position, the result has no
-- other value for another index range.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): a, else "0101" (0 to 3)) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (case i, 0: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](a, b), 1: (select (a(3) = '1'): a, else "0101" (0 to 3)), others: b) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign s : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]((select (c = '1'): a, else "0101" (0 to 3)), b) as type 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign f : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ((select (c = '1'): a, else "0101" (0 to 3)) = b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign g : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned]((select (c = '1'): a, else "0101" (0 to 3)) as type 10, 1) as type 6
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6
-- CHECK-NEXT: item 5: assign h : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 53(0 to 1) as type 7
-- CHECK-NEXT: item 6: assign k : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 53(2 to 3) as type 7
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: 4
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign u : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (select (c = '1'): ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](a) as type 20, else ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic_vector](a, c) as type 20)(2)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: tristate w : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (c = '1')
-- CHECK-NEXT: data: a
-- CHECK-NEXT: off: 'Z'
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of r: item 1; unresolved
-- CHECK-NEXT: sources of s: item 2; unresolved
-- CHECK-NEXT: sources of u: item 8; unresolved
-- CHECK-NEXT: sources of n: item 7; unresolved
-- CHECK-NEXT: sources of f: item 3; unresolved
-- CHECK-NEXT: sources of g: item 4; elements resolved
-- CHECK-NEXT: sources of w: item 9; elements resolved
-- CHECK-NEXT: sources of h: item 5; unresolved
-- CHECK-NEXT: sources of k: item 6; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  function pick(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector;
  function one_of(i : natural; d, e : std_ulogic_vector) return std_ulogic_vector;
  function either(c : std_ulogic; d : std_ulogic_vector) return std_ulogic_vector;
  function size(d : std_ulogic_vector) return natural;
  function drive(en : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_logic_vector;
end package;
package body p is
  -- 3 downto 0 on one path and 0 to 3 on the other.
  function pick(c : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_ulogic_vector is
  begin
    if c = '1' then
      return d;
    end if;
    return 4x"5";
  end function;
  function one_of(i : natural; d, e : std_ulogic_vector) return std_ulogic_vector is
  begin
    case i is
      when 0 => return d and e;
      when 1 => return pick(d(d'left), d);
      when others => return e;
    end case;
  end function;
  -- The same index range on both paths.
  function either(c : std_ulogic; d : std_ulogic_vector) return std_ulogic_vector is
  begin
    if c = '1' then
      return not d;
    end if;
    return d or c;
  end function;
  function size(d : std_ulogic_vector) return natural is
  begin
    return d'length;
  end function;
  function drive(en : std_ulogic; d : std_ulogic_vector(3 downto 0)) return std_logic_vector is
  begin
    if en = '1' then
      return d;
    end if;
    return "ZZZZ";
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.p.all;
entity top is
  port (a, b : in std_ulogic_vector(3 downto 0); c : in std_ulogic; i : in natural range 0 to 2;
        q, r, s : out std_ulogic_vector(7 downto 4); u : out std_ulogic; n : out natural;
        f : out boolean; g : out unsigned(3 downto 0); w : out std_logic_vector(3 downto 0);
        h, k : out std_ulogic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  -- An assignment takes the elements by position (LRM 10.5.2.2).
  q <= pick(c, a);
  r <= one_of(i, a, b);
  -- So do the operators (LRM 9.2.2, 9.2.3, 9.2.5).
  s <= pick(c, a) and b;
  f <= pick(c, a) = b;
  g <= unsigned(pick(c, a)) + 1;
  (h, k) <= std_ulogic_vector'(pick(c, a));
  -- All values have the same length.
  n <= size(pick(c, a));
  -- The index is one of the range that all values have.
  u <= either(c, a)(2);
  w <= drive(c, a);
end architecture;
