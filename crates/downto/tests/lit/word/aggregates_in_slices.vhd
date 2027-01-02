-- An aggregate that is assigned to a slice in a loop or a procedure has the index
-- range of the slice as it is in this iteration and this call: `others` has all
-- of it, elements by position begin at its left bound, and named ones go in its
-- direction, so that `1 => a, 0 => b` gives a to the left element of a descending
-- slice. The slice can be a null one, and can have the range of an array (WS-9,
-- LRM 8.5, 9.3.3.3, 10.5.2.2, 10.6.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK: type 8: ieee.std_logic_1164.std_ulogic_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 9: ux01 = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '1'
-- CHECK-NEXT: type 10: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 11: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 3 downto 3) of type 1
-- CHECK-NEXT: type 12: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 13: std_ulogic_vector = ieee.std_logic_1164.std_ulogic_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port clk : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port i0 : in type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port z : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port m : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 14: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 3 downto 2) of type 1
-- CHECK-NEXT: type 15: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 2 downto 2) of type 1
-- CHECK-NEXT: type 16: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 1 downto 1) of type 1
-- CHECK-NEXT: type 17: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 0 downto 0) of type 1
-- CHECK-NEXT: expr 9 : type 9 = ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: expr 12 : type 10 = (1 => a, 0 => b)
-- CHECK-NEXT: expr 28 : type 10 = (others => a)
-- CHECK-NEXT: expr 35 : type 10 = (1 => '1', 0 => '0')
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2, 3, 4, 5
-- CHECK-NEXT: item 0: assign x(3 downto 2) : type 14, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (d(1) = '1'): d(3 downto 2), else (others => expr 9)
-- CHECK-NEXT: item 1: assign x(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (d(0) = '1'): d(1 downto 0), else (others => expr 9)
-- CHECK-NEXT: item 2: assign y(3 downto 2) : type 14, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 12 as type 14
-- CHECK-NEXT: item 3: assign y(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 12
-- CHECK-NEXT: item 4: assign z(3 downto 2) : type 14, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a, others => b)
-- CHECK-NEXT: item 5: assign z(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a, others => b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7
-- CHECK-NEXT: item 6: assign p(3 downto 2) : type 14, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => a)
-- CHECK-NEXT: item 7: assign p(1 downto 0) : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign n : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 downto 3 => (3 => b, others => a), 2 downto 2 => (3 => b, others => a)(2 downto 2), 1 downto 1 => expr 28(1 downto 1), 0 downto 0 => expr 28(0 downto 0))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 9, 10, 11, 12
-- CHECK-NEXT: item 9: assign m(3 downto 3) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 35 as type 14(3 downto 3)
-- CHECK-NEXT: item 10: assign m(2 downto 2) : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => a)
-- CHECK-NEXT: item 11: assign m(1 downto 1) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 35(1 downto 1)
-- CHECK-NEXT: item 12: assign m(0 downto 0) : type 17, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 13
-- CHECK-NEXT: item 13: register w : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' 'L' to '1' 'H': hold with (i0)(1 downto 0) => (others => d(0)) with (i0)(3 downto 2) => (others => d(1))
-- CHECK-NEXT: initial: ((0, 0, 0, 0) (3 downto 0), (0, 0, 0, 0) (3 downto 0), (0, 0, 0, 0) (3 downto 0), (0, 0, 0, 0) (3 downto 0)) (0 to 3), default
-- CHECK-NEXT: sources of x: item 0, item 1; unresolved
-- CHECK-NEXT: sources of y: item 2, item 3; unresolved
-- CHECK-NEXT: sources of z: item 4, item 5; unresolved
-- CHECK-NEXT: sources of p: item 6, item 7; unresolved
-- CHECK-NEXT: sources of n: item 8; unresolved
-- CHECK-NEXT: sources of m: item 9, item 10, item 11, item 12; unresolved
-- CHECK-NEXT: sources of w: item 13; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (d : in std_ulogic_vector(3 downto 0); a, b, clk : in std_ulogic; i0 : in natural range 0 to 3; x, y, z, p, n, m : out std_ulogic_vector(3 downto 0));
end entity;
architecture rtl of top is
  type words is array (0 to 3) of std_ulogic_vector(3 downto 0);
  signal w : words;
  procedure fill(signal s : out std_ulogic_vector; like : in std_ulogic_vector; e : in std_ulogic) is
  begin
    s(like'range) <= (others => e);
  end procedure;
begin
  process (all)
  begin
    for i in 0 to 1 loop
      if d(i) = '1' then
        x(i * 2 + 1 downto i * 2) <= d(i * 2 + 1 downto i * 2);
      else
        x(i * 2 + 1 downto i * 2) <= (others => a and b);
      end if;
      y(i * 2 + 1 downto i * 2) <= (1 => a, 0 => b);
      z(i * 2 + 1 downto i * 2) <= (a, others => b);
    end loop;
  end process;
  process (all)
  begin
    for i in 0 to 1 loop
      fill(p, d(i * 2 + 1 downto i * 2), a);
    end loop;
  end process;
  process (all)
    variable v : std_ulogic_vector(3 downto 0);
  begin
    v := d;
    for i in 0 to 2 loop
      v(i - 1 downto 0) := (others => a);
      v(3 downto 3) := (i => b);
      v(3 downto i + 1) := (3 => b, others => a);
    end loop;
    n <= v;
  end process;
  process (all)
  begin
    for i in 0 to 1 loop
      m(i * 2 + 1 downto i * 2) <= (1 => '1', 0 => '0');
      m(d(i * 2 downto i * 2)'range) <= (others => a);
    end loop;
  end process;
  process (clk)
  begin
    if rising_edge(clk) then
      for i in 0 to 1 loop
        w(i0)(i * 2 + 1 downto i * 2) <= (others => d(i));
      end loop;
    end if;
  end process;
end architecture;
