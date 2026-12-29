-- A unit stands once for all its instances, and a generate statement gives the
-- processes of each value of its parameter (WS-1, WS-13).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: process in block 2 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y(1) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a(1), a(0))
-- CHECK-NEXT: process in block 4 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y(0) : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a(0)
-- CHECK-NEXT: sources of y: item 0, item 1; elements resolved
-- CHECK: unit 1: work.top(rtl)
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  generic (n : positive);
  port (a : in std_logic_vector(n - 1 downto 0); y : out std_logic_vector(n - 1 downto 0));
end entity;
architecture rtl of leaf is
begin
  g : for i in a'range generate
    e : if i = 0 generate
      y(i) <= a(i);
    else generate
      y(i) <= a(i) xor a(i - 1);
    end generate;
  end generate;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic_vector(1 downto 0); x, y : out std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  u : entity work.leaf generic map (2) port map (a, x);
  v : entity work.leaf generic map (2) port map (b, y);
end architecture;
