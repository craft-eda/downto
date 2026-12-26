-- A parameter without an index range takes that of its argument (LRM 4.2.2.1,
-- 5.3.2.2). Where only the running design gives the argument one, or a value a
-- subtype is made of, the parameter is open, and the subtypes and aliases that
-- the body makes of it have expressions as bounds, also of the elements of an
-- array or record (DS-3, DS-10, LRM 6.3, 14.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 2: ieee.numeric_std.unresolved_unsigned array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: ieee.numeric_std.unresolved_unsigned array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 5: unsigned = ieee.numeric_std.unresolved_unsigned array (type 0 range <>) of type 1
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: ieee.numeric_std.unresolved_unsigned array (type 0 range <>) of type 1
-- CHECK-NEXT: type 8: parts = work.arrays.parts record (head : type 5; tail : type 5)
-- CHECK-NEXT: type 9: ux01 = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '1'
-- CHECK-NEXT: type 10: bytes = work.arrays.bytes array (type 0 range <>) of type 5
-- CHECK-NEXT: type 11: result = ieee.numeric_std.unresolved_unsigned array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 12: ieee.numeric_std.unresolved_unsigned array (type 0 range 7 downto 4) of type 1
-- CHECK-NEXT: type 13: result = ieee.numeric_std.unresolved_unsigned array (type 0 range (width - 1) downto 0) of type 1
-- CHECK-NEXT: type 14: ieee.numeric_std.unresolved_unsigned array (type 0 range (x'length - 1) downto 0) of type 1
-- CHECK-NEXT: type 15: ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 16: ieee.numeric_std.unresolved_unsigned array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 17: work.arrays.parts record (head : type 2; tail : type 16)
-- CHECK-NEXT: type 18: ieee.numeric_std.unresolved_unsigned array (type 0 range x'range(1)) of type 1
-- CHECK-NEXT: type 19: ieee.numeric_std.unresolved_unsigned array (type 0 range ((x'length / 2) - 1) downto 0) of type 1
-- CHECK-NEXT: type 20: work.arrays.parts record (head : type 18; tail : type 19)
-- CHECK-NEXT: type 21: work.arrays.bytes array (type 0 range 0 to 4) of type 2
-- CHECK-NEXT: type 22: unresolved_unsigned = ieee.numeric_std.unresolved_unsigned array (type 0 range <>) of type 1
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port u : in type 2, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port o : out type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port p : out type 3, elements resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic] at
-- CHECK-NEXT: port q : out type 1, unresolved at
-- CHECK-NEXT: port r : out type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on u at
-- CHECK-NEXT: o <= subprogram 0(u, 8) as type 3
-- CHECK-NEXT: process in block 0: assignment on u, n at
-- CHECK-NEXT: p <= subprogram 1(u(n downto 0), (n + 4)) as type 3
-- CHECK-NEXT: process in block 0: assignment on u, n at
-- CHECK-NEXT: q <= ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](subprogram 2(u).tail(0), subprogram 3(u(n downto 0)).tail(0)) : type 9
-- CHECK-NEXT: process in block 0: assignment on u at
-- CHECK-NEXT: r <= subprogram 4(u)(1)(0)
-- CHECK-NEXT: subprogram 0: function work.arrays.pad[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned] return type 5 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: parameter width : constant in type 0 = 8 at
-- CHECK-NEXT: variable z : type 11 = "00000000" (7 downto 0) at
-- CHECK-NEXT: for i : type 6 in 3 downto 0 loop at
-- CHECK-NEXT: z(i) := x(i)
-- CHECK-NEXT: z(7 downto 4) := (7 downto 4 => x(3)) : type 12
-- CHECK-NEXT: return value z as type 11
-- CHECK-NEXT: subprogram 1: function work.arrays.pad[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned] return type 5 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: parameter width : constant in type 0 at
-- CHECK-NEXT: variable z : type 13 = (others => '0') at
-- CHECK-NEXT: for i : type 6 in x as type 14'range(1) loop at
-- CHECK-NEXT: z(i) := x as type 14(i)
-- CHECK-NEXT: z(z'high downto x as type 14'length) := (z'high downto x as type 14'length => x as type 14(x as type 14'high)) : type 7
-- CHECK-NEXT: return value z as type 13
-- CHECK-NEXT: subprogram 2: function work.arrays.split[ieee.numeric_std.unresolved_unsigned return work.arrays.parts] return type 8 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: variable r : type 17 at
-- CHECK-NEXT: r.head := x
-- CHECK-NEXT: r.tail := x(1 downto 0)
-- CHECK-NEXT: return value r
-- CHECK-NEXT: subprogram 3: function work.arrays.split[ieee.numeric_std.unresolved_unsigned return work.arrays.parts] return type 8 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: variable r : type 20 at
-- CHECK-NEXT: r.head := x
-- CHECK-NEXT: r.tail := x(r.tail'range(1))
-- CHECK-NEXT: return value r
-- CHECK-NEXT: subprogram 4: function work.arrays.table[ieee.numeric_std.unresolved_unsigned return work.arrays.bytes] return type 10 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: variable r : type 21 at
-- CHECK-NEXT: r := (others => x) : type 21
-- CHECK-NEXT: for i : type 6 in 1 to 4 loop at
-- CHECK-NEXT: r(i) := ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](r((i - 1)), 1) as type 2
-- CHECK-NEXT: return value r
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package arrays is
  type bytes is array (natural range <>) of unsigned;
  type parts is record
    head, tail : unsigned;
  end record;
  function pad(x : unsigned; width : natural) return unsigned;
  function split(x : unsigned) return parts;
  function table(x : unsigned) return bytes;
end package;
package body arrays is
  function pad(x : unsigned; width : natural) return unsigned is
    subtype result is unsigned(width - 1 downto 0);
    alias y : unsigned(x'length - 1 downto 0) is x;
    variable z : result := (others => '0');
  begin
    for i in y'range loop
      z(i) := y(i);
    end loop;
    z(z'high downto y'length) := (z'high downto y'length => y(y'high));
    return result(z);
  end function;
  function split(x : unsigned) return parts is
    variable r : parts(head(x'range), tail(x'length / 2 - 1 downto 0));
  begin
    r.head := x;
    r.tail := x(r.tail'range);
    return r;
  end function;
  function table(x : unsigned) return bytes is
    variable r : bytes(0 to x'length)(x'range);
  begin
    r := (others => x);
    for i in r'low + 1 to r'high loop
      r(i) := r(i - 1) + 1;
    end loop;
    return r;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.arrays.all;
entity top is
  port (n : in natural; u : in unsigned(3 downto 0); o, p : out unsigned(7 downto 0); q, r : out std_ulogic);
end entity;
architecture rtl of top is
begin
  o <= pad(u, 8);
  p <= pad(u(n downto 0), n + 4);
  q <= split(u).tail(0) xor split(u(n downto 0)).tail(0);
  r <= table(u)(1)(0);
end architecture;
