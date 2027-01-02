-- A slice with bounds that are not static is a part of an `update`, with the
-- bounds of the source (WS-8). The driver is for the longest static prefix, the
-- whole signal here (LRM 14.7.2). The value has as many elements as the slice: the
-- distance between the bounds where these are one value plus static offsets, and
-- else the length of the value assigned (LRM 10.5.2.2, 10.6.2.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register q : type 6, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' 'L' to '1' 'H': select (en = '1'): expr 8 with ((n + 3) downto n) => d(7 downto 4) as type 16, else expr 8
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) (31 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register r : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' 'L' to '1' 'H': hold with (((expr 21 * 8) + 1) to ((expr 21 + 1) * 8)) => d as type 17
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) (1 to 32), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign s : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (7 downto 0) with ((n + 1) downto n) => e as type 18
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: latch t : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: (en = '1')
-- CHECK-NEXT: data: hold with (n downto 0) => e as type 18
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), default
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign u : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d with ((n + 2) downto expr 50) => ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](d(expr 50 downto n)) as type 18
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of r: item 1; unresolved
-- CHECK-NEXT: sources of s: item 2; unresolved
-- CHECK-NEXT: sources of t: item 3; unresolved
-- CHECK-NEXT: sources of u: item 4; unresolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  port (clk, en, a : in std_ulogic; n : in natural range 0 to 3; i : in unsigned(1 downto 0);
        d : in std_ulogic_vector(7 downto 0); e : in std_ulogic_vector(1 to 2);
        q : out std_ulogic_vector(31 downto 0); r : out std_ulogic_vector(1 to 32);
        s, t, u : out std_ulogic_vector(7 downto 0));
end entity;
architecture rtl of top is
begin
  -- A register. The last of two writes in a cycle counts where they meet.
  process (clk)
  begin
    if rising_edge(clk) then
      q(8 * n + 7 downto 8 * n) <= d;
      if en = '1' then
        q(n + 3 downto n) <= d(7 downto 4);
      end if;
    end if;
  end process;
  -- The other direction, and bounds with a common factor and a conversion.
  process (clk)
  begin
    if rising_edge(clk) then
      r(to_integer(i) * 8 + 1 to (to_integer(i) + 1) * 8) <= d;
    end if;
  end process;
  -- Elements that no write touches have the value of the first assignment.
  process (all)
  begin
    s <= (others => '0');
    s(n + 1 downto n) <= e;
  end process;
  -- They keep the value of the driver in a latch. The value tells how long the
  -- slice is, and where it is zero nothing is assigned.
  process (all)
  begin
    if en = '1' then
      t(n downto 0) <= e;
      t(n - 1 downto n) <= "";
    end if;
  end process;
  -- A read behind the write in a variable.
  process (all)
    variable v : std_ulogic_vector(7 downto 0);
  begin
    v := d;
    v(n + 2 downto n + 1) := not v(n + 1 downto n);
    u <= v;
  end process;
end architecture;
