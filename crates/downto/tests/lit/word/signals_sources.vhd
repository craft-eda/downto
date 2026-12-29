-- Each signal of a unit lists the drivers and ports that are its sources: the
-- items, the processes that are refused, and the connections of blocks and
-- instances. A port has its sources too, and one that nothing drives has no
-- entry (WS-10, LRM 6.4.2.3, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of o: item 0; resolved
-- CHECK-NEXT: sources of work.p.common: item 1; resolved
-- CHECK: sources of q: item 2; resolved
-- CHECK-NEXT: sources of many: item 0, item 1, block 1 connection 0, instance 0 connection 1; resolved
-- CHECK-NEXT: sources of slow: item 3, process 3; resolved
-- CHECK-NEXT: sources of both: instance 0 connection 2, instance 1 connection 2; resolved
-- CHECK-NEXT: sources of v: item 4, item 5, instance 1 connection 1, instance 2 connection 0; elements resolved
-- CHECK-NEXT: sources of u: item 6, item 7; unresolved
-- CHECK-NEXT: sources of o: item 8; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  signal common : std_logic;
end package;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity cell is port (i : in std_logic; o : out std_logic; b : inout std_logic); end entity;
architecture rtl of cell is
begin
  o <= i;
  common <= i;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is port (a, b : in std_logic; q : out std_logic); end entity;
architecture rtl of top is
  signal many, alone, idle, slow, both : std_logic;
  signal v : std_logic_vector(3 downto 0);
  signal u : std_ulogic_vector(1 downto 0);
  component black is port (x : out std_logic; y : in std_logic); end component;
begin
  many <= a;
  many <= b;
  q <= many;
  slow <= a after 1 ns, b after 2 ns;
  slow <= idle;
  g : block is
    port (o : out std_logic);
    port map (o => many);
  begin
    o <= a and b;
  end block;
  c : entity work.cell port map (i => a, o => many, b => both);
  d : entity work.cell port map (i => b, o => v(0), b => both);
  e : component black port map (x => v(1), y => a);
  v(3 downto 2) <= (a, b);
  v(2 downto 1) <= (a, b);
  u(0) <= a;
  u(1) <= b;
end architecture;
