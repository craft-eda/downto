-- Parts of a signal that are assigned apart are registers of their own. An index
-- that is not static is an `update` of what the register holds, in the array that
-- it selects from (WS-4, WS-5, WS-7, LRM 14.7.2, RTL 6.5.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 8 : type 11 = (r = '1')
-- CHECK-NEXT: expr 38 : type 5 = hold with (i) => d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register s : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': (s(2 downto 0) & d) as type 5
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: register t(3 downto 2) : type 12, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async expr 8: "00" (3 downto 2)
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': s(3 downto 2)
-- CHECK-NEXT: initial: (0, 0) (3 downto 2), default
-- CHECK-NEXT: item 2: register t(1 downto 0) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select expr 8: hold, else s(1 downto 0)
-- CHECK-NEXT: initial: (0, 0) (1 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: register u(3 downto 2) : type 12, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': w as type 13 as type 12
-- CHECK-NEXT: initial: (0, 0) (3 downto 2), default
-- CHECK-NEXT: item 4: register u(0) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling c from '1' 'H' to '0' 'L': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register m : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): hold with (i) => w, else hold
-- CHECK-NEXT: initial: ((0, 0) (1 downto 0), (0, 0) (1 downto 0), (0, 0) (1 downto 0), (0, 0) (1 downto 0)) (0 to 3), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register x : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (r = '1'): "0000" (3 downto 0)
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): expr 38 with (0) => '1', else expr 38
-- CHECK-NEXT: initial: (0, 0, 0, 0) (3 downto 0), default
-- CHECK-NEXT: sources of s: item 0; elements resolved
-- CHECK-NEXT: sources of t: item 1, item 2; elements resolved
-- CHECK-NEXT: sources of u: item 3, item 4; elements resolved
-- CHECK-NEXT: sources of x: item 6; elements resolved
-- CHECK-NEXT: sources of m: item 5; elements elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, r, en, d : in std_logic; i : in integer range 0 to 3; w : in std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
  type words is array (0 to 3) of std_logic_vector(1 downto 0);
  signal s, t, u, x : std_logic_vector(3 downto 0);
  signal m : words;
  alias b : std_logic_vector(0 to 3) is u;
begin
  -- A shift register, and one with a reset for a part.
  process (c) begin if rising_edge(c) then s <= s(2 downto 0) & d; end if; end process;
  process (c, r) begin
    if r = '1' then t(3 downto 2) <= "00"; elsif rising_edge(c) then t <= s; end if;
  end process;
  process (c) begin
    if rising_edge(c) then b(0 to 1) <= w; end if;
    if falling_edge(c) then b(3) <= d; end if;
  end process;
  -- A memory, and a value updated twice.
  process (c) begin if rising_edge(c) then if en = '1' then m(i) <= w; end if; end if; end process;
  process (c, r) begin
    if r = '1' then x <= (others => '0');
    elsif rising_edge(c) then x(i) <= d; if en = '1' then x(0) <= '1'; end if;
    end if;
  end process;
end architecture;
