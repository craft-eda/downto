-- A clock that is an expression at the port of an instance is driven by an item.
-- One that passes through a conversion function is not (WS-7, WS-11, LRM 6.5.6.3,
-- 14.7.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H' driven by an item: d
-- CHECK: sources of q: item 0; resolved
-- CHECK-NEXT: unit 1: work.plain(rtl)
-- CHECK: item 0: register q : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' 'L' to '1' 'H': d
-- CHECK: sources of q: item 0; resolved
-- CHECK-NEXT: unit 2: work.top(rtl)
-- CHECK: signal <l.c> in block 0 for instance 0 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <l.c> : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](c)
-- CHECK-NEXT: sources of q: instance 0 connection 2, instance 1 connection 2; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (c, d : in std_logic; q : out std_logic);
end entity;
architecture rtl of leaf is
begin
  process (c) begin if rising_edge(c) then q <= d; end if; end process;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity plain is
  port (c, d : in std_logic; q : out std_logic);
end entity;
architecture rtl of plain is
begin
  process (c) begin if rising_edge(c) then q <= d; end if; end process;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (c, d : in std_logic; q : out std_logic_vector(0 to 1));
end entity;
architecture rtl of top is
begin
  l : entity work.leaf port map (not c, d, q(0));
  p : entity work.plain port map (to_x01(c), d, q(1));
end architecture;
