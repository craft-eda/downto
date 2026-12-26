-- Where the time to disconnect a guarded target is not found the statement is
-- unknown: a specification is for a part of the signal, the target is an
-- aggregate, or it is an alias. A time with an error is unknown alone (DS-12,
-- LRM 6.6.2, 7.4, 11.6).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: std_logic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 1: ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 2: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 3: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 4: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 5: ieee.std_logic_1164.std_ulogic_vector array (type 3 range 1 downto 0) of type 4
-- CHECK-NEXT: unknown 0: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: unknown 1: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where the target is an aggregate and a disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: unknown 2: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where the target is an alias of a guarded signal (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the disconnection time: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: port a : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port b : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: block 1 g in 0: block guarded by (a = '1') : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: signal part : type 5, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: block 2 h in 0: block guarded by (a = '0') : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: signal x : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal y : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal z : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: process in block 1: assignment on b, guard at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: process in block 2: assignment on b, guard at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: process in block 2: assignment on b, guard at
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: process in block 2: assignment on b, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: y <= b
-- CHECK-NEXT: else
-- CHECK-NEXT: y <= null after unknown 3
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where the target is an aggregate and a disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where the target is an alias of a guarded signal (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic);
end entity;
architecture rtl of top is
begin
  g : block (a = '1') is
    signal part : std_logic_vector(1 downto 0) register;
    disconnect part(0) : std_logic after 1 ns;
  begin
    part <= guarded b & b;
  end block;
  h : block (a = '0') is
    signal x, y, z : std_logic register;
    alias other is z;
    disconnect x : std_logic after 1 ns;
    disconnect y : std_logic after nosuch;
  begin
    (x, z) <= guarded std_logic_vector'(b & b);
    other <= guarded b;
    y <= guarded b;
  end block;
end architecture;
