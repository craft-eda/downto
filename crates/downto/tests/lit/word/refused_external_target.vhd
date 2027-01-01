-- A port of mode in has no driver to assign to, also by an external name. What
-- a guarded assignment to an external name of a guarded signal does while its
-- guard is FALSE is not in the design (DS-12, WS-12, LRM 6.5.2, 8.7, 11.6).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal b : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], bus at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of i: external in :top:u by :top, unknown; resolved
-- CHECK-NEXT: sources of b: unknown; resolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where the target is an external name of a guarded signal (in work.top(rtl))
-- CHECK-NEXT: port x : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port en : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 1 g in 0: block guarded by (en = '1') : type 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal guard : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:i : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: process input in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: :top:u:i has no driver that can be assigned
-- CHECK-NEXT: without item: :top:u:i
-- CHECK-NEXT: process guarded_bus in block 1 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know what the assignment does while its guard is false
-- CHECK-NEXT: sources of x: unknown; resolved
-- CHECK-NEXT: sources of d: unknown; resolved
-- CHECK-NEXT: sources of en: unknown; resolved
-- CHECK-NEXT: sources of :top:u:i: process 0, unknown; resolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process input has no items: :top:u:i has no driver that can be assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where the target is an external name of a guarded signal (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process guarded_bus has no items: the design does not know what the assignment does while its guard is false (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: what the assignment does while its guard is false is not lowered where the target is an external name of a guarded signal (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (i : in std_logic);
end entity;
architecture rtl of leaf is
  signal b : std_logic bus;
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (x, d, en : in std_logic);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (x);
  input : << signal .top.u.i : std_logic >> <= d;
  g : block (en = '1')
  begin
    guarded_bus : << signal .top.u.b : std_logic >> <= guarded d;
  end block;
end architecture;
