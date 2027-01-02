-- An edge has the values before and after it that the condition of the source
-- lets through: those of the function in the logic package or in STANDARD, or
-- every other value where the source asks for an event and a level (WS-7, LRM
-- 5.2.6, 16.2.4, 16.7, RTL 6.1.1, 6.1.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q(0) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register q(1) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling c from '1' 'H' to '0' 'L': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register q(2) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising b from '0' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register q(3) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling k from true to false: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: register q(4) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register q(5) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling c from 'U' 'X' '1' 'Z' 'W' 'L' 'H' '-' to '0': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register q(6) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': select (en = '1'): d, else hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: register q(7) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: register q(8) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling b from '1' to '0': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9
-- CHECK-NEXT: item 9: register q(9) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising k from false to true: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 10
-- CHECK-NEXT: item 10: register q(10) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: falling k from true to false: d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 11
-- CHECK-NEXT: item 11: register q(11) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 12
-- CHECK-NEXT: item 12: register q(12) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from 'U' 'X' '0' '1' 'Z' 'W' 'L' '-' to 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: register q(13) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising v(1) from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 14
-- CHECK-NEXT: item 14: register q(14) : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising v as type 10(1) from 'U' 'X' '0' 'Z' 'W' 'L' 'H' '-' to '1': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: register q(15) : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': select (en = '1'): d, else '0'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, item 10, item 11, item 12, item 13, item 14, item 15; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c : in std_logic; b : in bit; k : in boolean; v : in std_logic_vector(1 downto 0); en, d : in std_logic;
        q : out std_logic_vector(0 to 15));
end entity;
architecture rtl of top is
begin
  process (c) begin if rising_edge(c) then q(0) <= d; end if; end process;
  process (c) begin if falling_edge(c) then q(1) <= d; end if; end process;
  process (b) begin if rising_edge(b) then q(2) <= d; end if; end process;
  process (k) begin if falling_edge(k) then q(3) <= d; end if; end process;
  -- An event and a level, in either order and with another condition between.
  process (c) begin if c'event and c = '1' then q(4) <= d; end if; end process;
  process (c) begin if '0' = c and c'event then q(5) <= d; end if; end process;
  process (c) begin if c'event and en = '1' and c = '1' then q(6) <= d; end if; end process;
  process (c) begin if not c'stable and c = '1' then q(7) <= d; end if; end process;
  process (b) begin if b'event and b = '0' then q(8) <= d; end if; end process;
  process (k) begin if k'event and k then q(9) <= d; end if; end process;
  process (k) begin if not k'stable and not k then q(10) <= d; end if; end process;
  -- The value before too.
  process (c) begin if c'event and c = '1' and c'last_value = '0' then q(11) <= d; end if; end process;
  -- 'H' and 'L' are levels like '1' and '0' (LRM 16.8.2.4.2).
  process (c) begin if c'event and c = 'H' then q(12) <= d; end if; end process;
  -- An element of a vector, and an alias of one.
  process (v(1)) begin if rising_edge(v(1)) then q(13) <= d; end if; end process;
  process (v)
    alias w : std_logic_vector(0 to 1) is v;
  begin
    if w(1)'event and w(1) = '1' then q(14) <= d; end if;
  end process;
  -- Two conditions for one edge are one.
  process (c) begin
    if rising_edge(c) then q(15) <= '0'; end if;
    if rising_edge(c) and en = '1' then q(15) <= d; end if;
  end process;
end architecture;
