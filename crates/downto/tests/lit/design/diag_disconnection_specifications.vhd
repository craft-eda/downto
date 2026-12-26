-- Where more than one disconnection specification or one with another type
-- mark names a signal, the time is not known, nor for a part of it. The other
-- signals keep theirs. A target of signals of which some are guarded is an
-- error (DS-12, LRM 7.4, 11.6).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: std_logic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 3: ieee.std_logic_1164.std_ulogic_vector array (type 1 range 1 downto 0) of type 2
-- CHECK-NEXT: type 4: ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 5: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: unknown 1: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: unknown 2: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: unknown 3: what the assignment does while its guard is false: error, DT0371 at t.vhd:{{[0-9.]+}}: the target names guarded and unguarded signals: it must be either a guarded or an unguarded target (LRM 11.6)
-- CHECK-NEXT: unknown 4: what the assignment does while its guard is false: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: port a : in type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port v : in type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: block 1 g in 0: block guarded by (a = '1') : type 5 at
-- CHECK-NEXT: signal guard : type 5, unresolved at
-- CHECK-NEXT: signal twice : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal other : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal plain : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal part : type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: signal free : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: block 2 h in 0: block guarded by (a = '1') : type 5 at
-- CHECK-NEXT: signal guard : type 5, unresolved at
-- CHECK-NEXT: signal both : type 0, resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic], register at
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: process in block 1: assignment on v, guard at
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: plain <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: plain <= null
-- CHECK-NEXT: process in block 1: assignment on v, guard at
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: process in block 2: assignment on a, guard at
-- CHECK-NEXT: unknown 4
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0371]: the target names guarded and unguarded signals: it must be either a guarded or an unguarded target (LRM 11.6)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the assignment does while its guard is false is not lowered where it is not known which disconnection specification gives the delay (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in std_logic; v : in std_logic_vector(1 downto 0));
end entity;
architecture rtl of top is
begin
  g : block (a = '1') is
    signal twice, other, plain : std_logic register;
    signal part : std_logic_vector(1 downto 0) register;
    signal free : std_logic;
    disconnect twice : std_logic after 1 ns;
    disconnect twice : std_logic after 2 ns;
    disconnect other : std_ulogic after 1 ns;
    disconnect part(0) : std_logic after 1 ns;
  begin
    twice <= guarded a;
    other <= guarded a;
    part <= guarded v;
    plain <= guarded a;
    (plain, free) <= guarded v;
  end block;
  h : block (a = '1') is
    signal both : std_logic register;
    disconnect others : std_logic after 1 ns;
    disconnect all : std_logic after 2 ns;
  begin
    both <= guarded a;
  end block;
end architecture;
