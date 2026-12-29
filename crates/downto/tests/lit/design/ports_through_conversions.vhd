-- A conversion of a formal part is given with the port and its part, by the type
-- it converts to or the function it calls, and stands for the way from the port
-- to the actual. One of the actual part is an expression around the actual, for
-- the way back (DS-7, LRM 6.5.7.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type 0: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 1 to 4) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 0 to 2) of type 2
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 1 downto 0) of type 2
-- CHECK-NEXT: type 6: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: std.standard.integer range 3 downto 0
-- CHECK-NEXT: type 2: nibble = work.p.nibble array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 3: real = std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 4: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 6 range 1 to 2) of type 0
-- CHECK: instance x in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => ieee.std_logic_1164.to_stdulogic[std.standard.bit return ieee.std_logic_1164.std_ulogic](a) : type 4
-- CHECK-NEXT: subprogram 0(port 1) => b
-- CHECK-NEXT: type 2(port 2) => k
-- CHECK-NEXT: subprogram 1(port 3(0)) => c
-- CHECK-NEXT: subprogram 2(port 3(1 to 2)) => d
-- CHECK-NEXT: subprogram 1(port 4(1)) => subprogram 1(e) : type 0
-- CHECK-NEXT: port 4(0) => f
-- CHECK-NEXT: type 3(port 5) => r
-- CHECK-NEXT: subprogram 0: function work.p.one_bit[ieee.std_logic_1164.std_ulogic return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter b : constant in type 4 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value ieee.std_logic_1164.to_bit[ieee.std_logic_1164.std_ulogic, std.standard.bit return std.standard.bit](b, '0') : type 0
-- CHECK-NEXT: subprogram 1: function work.p.inv[std.standard.bit return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter b : constant in type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value (not b) : type 5
-- CHECK-NEXT: subprogram 2: function work.p.reduce[std.standard.bit_vector return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter v : constant in type 7 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value v(1)
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type nibble is array (3 downto 0) of bit;
  function one_bit (b : std_ulogic) return bit;
  function inv (b : bit) return bit;
  function reduce (v : bit_vector) return bit;
end package;
package body p is
  function one_bit (b : std_ulogic) return bit is begin return to_bit(b); end function;
  function inv (b : bit) return bit is begin return not b; end function;
  function reduce (v : bit_vector) return bit is begin return v(v'left); end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity leaf is
  port (
    i : in std_ulogic;
    o : out std_ulogic;
    v : out bit_vector(1 to 4);
    w : out bit_vector(0 to 2);
    io : inout bit_vector(1 downto 0);
    n : out integer);
end entity;
architecture rtl of leaf is begin end architecture;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal a, b, c, d, e, f, g : bit;
  signal k : nibble;
  signal r : real;
begin
  x : entity work.leaf
    port map (
      i => to_stdulogic(a), one_bit(o) => b, nibble(v) => k,
      inv(w(0)) => c, reduce(w(1 to 2)) => d,
      inv(io(1)) => inv(e), io(0) => f, real(n) => r);
end architecture;
