-- A case statement of a process gives a `case` with its choices, of each type and in each
-- kind of process. A target that an alternative leaves as it is has a latch or keeps its
-- value at an edge, one that all of them assign has neither. A selector with a static
-- value chooses at once (WS-8, WS-9, LRM 10.9).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1
-- CHECK-NEXT: item 0: assign q(0) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case s, idle: a, run to halt: b
-- CHECK-NEXT: item 1: assign q(1) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case i, 0 | 2 | 5 to 6: a, 1 | 4 downto 3: b, others: c
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: latch q(2) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case a, '0': true, 'X' | 'Z': true, others: false
-- CHECK-NEXT: data: case a, '0': '1', others: 'X'
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: assign q(3) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case v, "00" (0 to 1) | "01" (0 to 1): a, "1Z" (0 to 1): b, others: '0'
-- CHECK-NEXT: item 4: latch q(4) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: case v, "00" (0 to 1) | "01" (0 to 1): false, others: true
-- CHECK-NEXT: data: case v, "1Z" (0 to 1): b, others: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: register s : type 7, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async (en = '0'): idle
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': case s, idle: (select (a = '1'): run, else hold), run: halt, halt: hold
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: register r : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: async case v, "11" (0 to 1): true, others: false: "00" (1 downto 0)
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': (a & b) as type 4
-- CHECK-NEXT: initial: (0, 0) (1 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7, 8
-- CHECK-NEXT: item 7: assign p(0) : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: case (select (a = '1'): 3, else i), 0 to 3: b, others: c
-- CHECK-NEXT: item 8: assign p(1) : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of q: item 0, item 1, item 2, item 3, item 4; elements resolved
-- CHECK-NEXT: sources of p: item 7, item 8; elements resolved
-- CHECK-NEXT: sources of r: item 6; elements resolved
-- CHECK-NEXT: sources of s: item 5; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b, c, en : in std_logic; i : in integer range 0 to 7; v : in std_logic_vector(1 downto 0);
        q : out std_logic_vector(0 to 4); p : out std_logic_vector(0 to 1); r : buffer std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
  type state is (idle, run, halt);
  signal s : state;
begin
  -- Enumeration literals and integers, ranges, and a value for the rest.
  process (all) begin
    case s is
      when idle => q(0) <= a;
      when run to halt => q(0) <= b;
    end case;
    case i is
      when 0 | 2 | 5 to 6 => q(1) <= a;
      when 1 | 4 downto 3 => q(1) <= b;
      when others => q(1) <= c;
    end case;
  end process;
  -- Metavalues are choices like any other value.
  process (all) begin
    case a is
      when '0' => q(2) <= '1';
      when 'X' | 'Z' => q(2) <= 'X';
      when others => null;
    end case;
  end process;
  process (all) begin
    q(3) <= '0';
    case v is
      when "00" | "01" => q(3) <= a;
      when "1Z" => q(3) <= b; q(4) <= b;
      when others => q(4) <= a;
    end case;
  end process;
  -- A register with a state.
  process (c, en) begin
    if en = '0' then
      s <= idle;
    elsif rising_edge(c) then
      case s is
        when idle => if a = '1' then s <= run; end if;
        when run => s <= halt;
        when halt => null;
      end case;
    end if;
  end process;
  -- An edge in an alternative.
  process (c, v) begin
    case v is
      when "11" => r <= "00";
      when others => if rising_edge(c) then r <= a & b; end if;
    end case;
  end process;
  -- A variable as the selector, and static selectors.
  process (all)
    variable k : integer range 0 to 7;
  begin
    k := i;
    if a = '1' then k := 3; end if;
    case k is
      when 0 to 3 => p(0) <= b;
      when others => p(0) <= c;
    end case;
    for j in 0 to 1 loop
      case j is
        when 0 => k := 2;
        when others => p(j) <= a;
      end case;
    end loop;
    case k is
      when 2 => null;
      when others => p(1) <= b;
    end case;
  end process;
end architecture;
