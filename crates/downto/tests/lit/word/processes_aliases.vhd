-- The elements of a value match those of a target from left to right, whatever
-- index values an alias or an aggregate gives them, also where the object is
-- assigned in parts (WS-5, LRM 6.6.2, 10.5.2.2, 10.6.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 2 : type 3 = x as type 5 as type 3
-- CHECK-NEXT: expr 13 : type 3 = x as type 5 as type 3
-- CHECK-NEXT: expr 27 : type 9 = x(1 downto 0) as type 10 as type 9
-- CHECK-NEXT: expr 44 : type 5 = type 3'(x) as type 5
-- CHECK-NEXT: expr 46 : type 12 = expr 44(0 to 2) as type 12
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign y(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '0', else expr 2(3)
-- CHECK-NEXT: item 1: assign y(2 downto 0) : type 13, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 2(2 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign z : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 => (select (a = '1'): a, else expr 13(3)), 2 downto 0 => expr 13(2 downto 0))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4, 5, 6
-- CHECK-NEXT: item 3: assign s(3 downto 3) : type 14, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (3 downto 3)
-- CHECK-NEXT: item 4: assign s(2) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '1', else expr 27(2)
-- CHECK-NEXT: item 5: assign s(1 downto 1) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 27(1 downto 1)
-- CHECK-NEXT: item 6: assign s(0 downto 0) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0" (0 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: assign k(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '0', else '1'
-- CHECK-NEXT: item 8: assign k(2 downto 0) : type 13, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0UX" (2 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9, 10, 11, 12
-- CHECK-NEXT: item 9: assign m(3) : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '0', else expr 46(3)
-- CHECK-NEXT: item 10: assign m(2 downto 1) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 46(2 downto 1)
-- CHECK-NEXT: item 11: assign m(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 12: assign n : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 44(3)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: assign p : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14
-- CHECK-NEXT: item 14: assign q : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: x with (i) => '0' with (2 downto 1)(i) => a
-- CHECK-NEXT: sources of p: item 13; elements resolved
-- CHECK-NEXT: sources of y: item 0, item 1; elements resolved
-- CHECK-NEXT: sources of z: item 2; elements resolved
-- CHECK-NEXT: sources of s: item 3, item 4, item 5, item 6; elements resolved
-- CHECK-NEXT: sources of k: item 7, item 8; elements resolved
-- CHECK-NEXT: sources of m: item 9, item 10, item 11; elements resolved
-- CHECK-NEXT: sources of n: item 12; resolved
-- CHECK-NEXT: sources of q: item 14; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic; x : in std_logic_vector(3 downto 0); p, y, z, s, k : out std_logic_vector(3 downto 0);
        m : out std_logic_vector(3 downto 0); n : out std_logic;
        i : in natural range 0 to 3; q : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  alias yy : std_logic_vector(0 to 3) is y;
  alias mid : std_logic_vector(7 to 8) is s(2 downto 1);
  alias back : std_logic_vector(5 downto 4) is mid;
  alias low : std_logic_vector(2 downto 1) is q(2 downto 1);
  alias kk : std_logic_vector(0 to 3) is k;
begin
  -- y(3) is the leftmost element, and gets x(3).
  process (all) begin
    yy <= x;
    if a = '1' then
      y(3) <= '0';
    end if;
  end process;
  process (all)
    variable v : std_logic_vector(3 downto 0);
    alias vv : std_logic_vector(0 to 3) is v;
  begin
    vv := x;
    if a = '1' then
      v(3) := a;
    end if;
    z <= v;
  end process;
  -- An alias of a slice, and an alias of that.
  process (all) begin
    s <= (others => '0');
    mid <= x(1 downto 0);
    if a = '1' then
      back(5) <= '1';
    end if;
  end process;
  -- A constant.
  process (all) begin
    kk <= "10UX";
    if a = '1' then
      k(3) <= '0';
    end if;
  end process;
  -- A slice in an aggregate.
  process (all) begin
    (m(3 downto 1), n) <= std_logic_vector'(x);
    m(0) <= a;
    if a = '1' then
      m(3) <= '0';
    end if;
  end process;
  p <= x;
  -- An index that is known at run time selects from the slice, here of a
  -- signal that is one item because of the other assignment.
  process (all) begin
    q <= x;
    q(i) <= '0';
    low(i) <= a;
  end process;
end architecture;
