-- A register has the initial value of its driver: the default value of the
-- signal, or the leftmost value of each scalar subtype, and says which of the two
-- it is (WS-3, LRM 6.4.2.3, 14.7.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11
-- CHECK-NEXT: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 1: register p : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK-NEXT: initial: 3, given
-- CHECK-NEXT: item 2: register v : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](v) as type 3
-- CHECK-NEXT: initial: (2, 3, 7, 6) (3 downto 0), given
-- CHECK-NEXT: item 3: register u(2 downto 1) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': v(3 downto 2) as type 16
-- CHECK-NEXT: initial: (3, 7) (2 downto 1), given
-- CHECK-NEXT: item 4: register i : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': 4
-- CHECK-NEXT: initial: 3, default
-- CHECK-NEXT: item 5: register n : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': 4
-- CHECK-NEXT: initial: 5, default
-- CHECK-NEXT: item 6: register o : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': o1
-- CHECK-NEXT: initial: (0, (0, 0, 0) (2 downto 0), 0), default
-- CHECK-NEXT: item 7: register m : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': m1
-- CHECK-NEXT: initial: ((3, (1, 0, 1) (2 downto 0), 2), (3, (1, 0, 1) (2 downto 0), 2)) (0 to 1), given
-- CHECK-NEXT: item 8: register m1(0).g(1) : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': '0'
-- CHECK-NEXT: initial: 0, given
-- CHECK-NEXT: item 9: register m1(1).g : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': m(0).g
-- CHECK-NEXT: initial: (1, 0, 1) (2 downto 0), given
-- CHECK-NEXT: item 10: register x(1, 1) : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': green
-- CHECK-NEXT: initial: 2, given
-- CHECK-NEXT: item 11: register y(0, 0) : type 8, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': y(1, 1)
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: sources of q: item 0; resolved
-- CHECK-NEXT: sources of p: item 1; resolved
-- CHECK-NEXT: sources of v: item 2; elements resolved
-- CHECK-NEXT: sources of u: item 3; elements resolved
-- CHECK-NEXT: sources of i: item 4; unresolved
-- CHECK-NEXT: sources of n: item 5; unresolved
-- CHECK-NEXT: sources of o: item 6; fields (resolved, unresolved, unresolved)
-- CHECK-NEXT: sources of m: item 7; elements fields (resolved, unresolved, unresolved)
-- CHECK-NEXT: sources of m1: item 8, item 9; elements fields (resolved, unresolved, unresolved)
-- CHECK-NEXT: sources of x: item 10; unresolved
-- CHECK-NEXT: sources of y: item 11; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c : in std_logic; d : in std_logic; q : out std_logic; p : out std_logic := '1');
end entity;
architecture rtl of top is
  type color is (red, green, blue);
  type pair is record
    f : std_logic;
    g : bit_vector(2 downto 0);
    h : color;
  end record;
  type pairs is array (0 to 1) of pair;
  type matrix is array (0 to 1, 1 downto 0) of color;
  signal v, u : std_logic_vector(3 downto 0) := "01HL";
  signal i : integer range 3 to 5;
  signal n : integer range 5 downto 3;
  signal o, o1 : pair;
  signal m, m1 : pairs := (others => ('1', "101", blue));
  signal x : matrix := ((red, green), (blue, red));
  signal y : matrix;
begin
  process (c) begin
    if rising_edge(c) then
      q <= d;
      p <= d;
      v <= not v;
      u(2 downto 1) <= v(3 downto 2);
      i <= 4;
      n <= 4;
      o <= o1;
      m <= m1;
      m1(1).g <= m(0).g;
      m1(0).g(1) <= '0';
      x(1, 1) <= green;
      y(0, 0) <= y(1, 1);
    end if;
  end process;
end architecture;
