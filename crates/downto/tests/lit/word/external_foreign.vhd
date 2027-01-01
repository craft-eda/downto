-- What an architecture with the attribute FOREIGN has in it is not elaborated, as
-- something else stands in its place. The unit below it is there by another
-- instance, and the external name is a source by that one alone (WS-10, WS-11,
-- LRM 8.7, 16.3, 20.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port q : out type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of q (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: q
-- CHECK-NEXT: sources of q: process 0; resolved
-- CHECK-NEXT: sources of s: external in :top:u by :top:g; resolved
-- CHECK: unit 1: work.drv(rtl)
-- CHECK: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of :top:u:s (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: :top:u:s
-- CHECK-NEXT: sources of :top:u:s: process 0; resolved
-- CHECK: unit 2: work.outside(rtl)
-- CHECK: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance x in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: sources of d: unknown; resolved
-- CHECK: unit 3: work.top(rtl)
-- CHECK: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => q
-- CHECK-NEXT: instance f in block 0: unit 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: instance g in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: sources of q: instance 0 connection 0; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of q has no item: what has the attribute FOREIGN can read the activity of q (LRM 20.5, 21.3.2.5) (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of :top:u:s has no item: what has the attribute FOREIGN can read the activity of :top:u:s (LRM 20.5, 21.3.2.5) (in work.drv(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (q : out std_logic);
end entity;
architecture rtl of leaf is
  signal s : std_logic;
begin
  q <= s;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity drv is
  port (d : in std_logic);
end entity;
architecture rtl of drv is
begin
  << signal .top.u.s : std_logic >> <= d;
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity outside is
  port (d : in std_logic);
end entity;
architecture rtl of outside is
  attribute foreign of rtl : architecture is "x";
begin
  x : entity work.drv port map (d);
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (d : in std_logic; q : out std_logic);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (q);
  f : entity work.outside port map (d);
  g : entity work.drv port map (d);
end architecture;
