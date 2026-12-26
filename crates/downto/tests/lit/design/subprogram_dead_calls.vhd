-- Recursion that ends at a size elaboration knows has one callee per size. The
-- call behind a condition that is known to end it is never executed, so it
-- names the callee that takes nothing from its calls (DS-10, LRM 10.8).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 4 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 5: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 1 to 4) of type 2
-- CHECK-NEXT: type 7: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 8: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 9: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 1 range 1 to 5) of type 2
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 1 range 2 to 5) of type 2
-- CHECK-NEXT: type 12: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 1 range 1 to 2) of type 2
-- CHECK-NEXT: type 14: std.standard.bit_vector array (type 1 range 2 to 4) of type 2
-- CHECK-NEXT: type 15: std.standard.bit_vector array (type 1 range 1 to 1) of type 2
-- CHECK-NEXT: type 16: std.standard.bit_vector array (type 1 range 1 to 3) of type 2
-- CHECK-NEXT: type 17: std.standard.bit_vector array (type 1 range 2 to 3) of type 2
-- CHECK-NEXT: type 18: std.standard.bit_vector array (type 1 range 1 to size) of type 2
-- CHECK-NEXT: type 19: std.standard.bit_vector array (type 1 range 2 to 2) of type 2
-- CHECK-NEXT: type 20: std.standard.bit_vector array (type 1 range 2 to 1) of type 2
-- CHECK-NEXT: type 21: bit_vector = std.standard.bit_vector array (type 1 range <>) of type 2
-- CHECK-NEXT: type 22: std.standard.bit_vector array (type 1 range 1 to x'length) of type 2
-- CHECK-NEXT: type 23: universal_integer range -9223372036854775808 to 9223372036854775807
-- CHECK-NEXT: type 24: std.standard.bit_vector array (type 1 range <>) of type 2
-- CHECK-NEXT: generic fast : type 0 = true at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port v : in type 3, unresolved at
-- CHECK-NEXT: port q : out type 1, unresolved at
-- CHECK-NEXT: port p : out type 2, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q <= subprogram 3(i, 4) : type 1
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: p <= subprogram 9(v) : type 2
-- CHECK-NEXT: subprogram 0: function work.top(rtl).log2[std.standard.integer, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: parameter size : constant in type 5 at
-- CHECK-NEXT: variable y : type 18 at
-- CHECK-NEXT: if (size = 1) : type 7
-- CHECK-NEXT: return value 0
-- CHECK-NEXT: return value (1 + subprogram 0((x / 2), (size - (size / 2)))) : type 9
-- CHECK-NEXT: subprogram 1: function work.top(rtl).log2[std.standard.integer, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: parameter size : constant in type 5 = 1 at
-- CHECK-NEXT: variable y : type 15 at
-- CHECK-NEXT: if true
-- CHECK-NEXT: return value 0
-- CHECK-NEXT: return value (1 + subprogram 0((x / 2), 1)) : type 9
-- CHECK-NEXT: subprogram 2: function work.top(rtl).log2[std.standard.integer, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: parameter size : constant in type 5 = 2 at
-- CHECK-NEXT: variable y : type 13 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value 0
-- CHECK-NEXT: return value (1 + subprogram 1((x / 2), 1)) : type 9
-- CHECK-NEXT: subprogram 3: function work.top(rtl).log2[std.standard.integer, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: parameter size : constant in type 5 = 4 at
-- CHECK-NEXT: variable y : type 6 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value 0
-- CHECK-NEXT: return value (1 + subprogram 2((x / 2), 2)) : type 9
-- CHECK-NEXT: subprogram 4: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 21 at
-- CHECK-NEXT: if (true and (x'length = 1)) : type 7
-- CHECK-NEXT: return value x as type 22(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 22(1) xor subprogram 4(x as type 22(2 to x as type 22'right))) : type 12
-- CHECK-NEXT: subprogram 5: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 19 at
-- CHECK-NEXT: if true
-- CHECK-NEXT: return value x as type 15(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 15(1) xor subprogram 4(x as type 15(2 to 1))) : type 12
-- CHECK-NEXT: subprogram 6: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 17 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x as type 13(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 13(1) xor subprogram 5(x as type 13(2 to 2))) : type 12
-- CHECK-NEXT: subprogram 7: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 14 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x as type 16(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 16(1) xor subprogram 6(x as type 16(2 to 3))) : type 12
-- CHECK-NEXT: subprogram 8: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 11 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x as type 6(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 6(1) xor subprogram 7(x as type 6(2 to 4))) : type 12
-- CHECK-NEXT: subprogram 9: function work.top(rtl).fold[std.standard.bit_vector return std.standard.bit] return type 2 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x as type 10(1)
-- CHECK-NEXT: else
-- CHECK-NEXT: return value (x as type 10(1) xor subprogram 8(x as type 10(2 to 5))) : type 12
-- FILE: t.vhd
entity top is
  generic (fast : boolean := true);
  port (i : in natural; v : in bit_vector(4 downto 0); q : out natural; p : out bit);
end entity;
architecture rtl of top is
  function log2(x : natural; size : positive) return natural is
    variable y : bit_vector(1 to size);
  begin
    if size = 1 then
      return 0;
    end if;
    return 1 + log2(x / 2, size - size / 2);
  end function;
  function fold(x : bit_vector) return bit is
    alias y : bit_vector(1 to x'length) is x;
  begin
    if fast and x'length = 1 then
      return y(1);
    else
      return y(1) xor fold(y(2 to y'right));
    end if;
  end function;
begin
  q <= log2(i, 4);
  p <= fold(v);
end architecture;
