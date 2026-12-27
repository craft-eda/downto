-- A recursive callee names itself, never a copy of its body, and two that call
-- each other name each other (DS-10, LRM 4.2.1, 4.3). A function of a package is one
-- callee, whether a call sees its declaration or its body. Where the argument
-- of a recursive call has another subtype, the call names the callee of that
-- subtype; a call that is never executed there names the one that takes nothing
-- from its calls (LRM 4.2.2, 5.3.2.2, 9.3.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 4: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 5: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 8: std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 3 downto 2) of type 1
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 11: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 0 range 1 downto 1) of type 1
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 0 range 0 downto 0) of type 1
-- CHECK-NEXT: type 14: std.standard.bit_vector array (type 0 range -1 downto 0) of type 1
-- CHECK-NEXT: type 15: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 16: std.standard.bit_vector array (type 0 range (x'length - 1) downto 0) of type 1
-- CHECK-NEXT: type 17: universal_integer range -9223372036854775808 to 9223372036854775807
-- CHECK-NEXT: type 18: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal q : type 3, unresolved at
-- CHECK-NEXT: signal o : type 4, unresolved at
-- CHECK-NEXT: signal p : type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: q <= subprogram 0(n) : type 5
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: o <= subprogram 2(n) : type 4
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: p <= subprogram 8(v) : type 1
-- CHECK-NEXT: subprogram 0: function work.math.factorial[std.standard.integer return std.standard.integer] return type 5 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: if (n < 2) : type 7
-- CHECK-NEXT: return value 1
-- CHECK-NEXT: return value (n * subprogram 0((n - 1))) : type 6
-- CHECK-NEXT: subprogram 1: function work.math(body).even[std.standard.integer return std.standard.boolean] return type 4 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: if (n = 0) : type 7
-- CHECK-NEXT: return value true
-- CHECK-NEXT: return value subprogram 2((n - 1)) : type 4
-- CHECK-NEXT: subprogram 2: function work.math.odd[std.standard.integer return std.standard.boolean] return type 4 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: if (n = 0) : type 7
-- CHECK-NEXT: return value false
-- CHECK-NEXT: return value subprogram 1((n - 1)) : type 4
-- CHECK-NEXT: subprogram 3: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 15 at
-- CHECK-NEXT: if (x as type 16'length = 1) : type 7
-- CHECK-NEXT: return value x as type 16(0)
-- CHECK-NEXT: return value (subprogram 3(x as type 16(x as type 16'high downto (x as type 16'length / 2))) xor subprogram 3(x as type 16(((x as type 16'length / 2) - 1) downto 0))) : type 11
-- CHECK-NEXT: subprogram 4: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 12 at
-- CHECK-NEXT: if true
-- CHECK-NEXT: return value x as type 13(0)
-- CHECK-NEXT: return value (subprogram 3(x as type 13(0 downto 0)) xor subprogram 3(x as type 13(-1 downto 0))) : type 11
-- CHECK-NEXT: subprogram 5: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 13 at
-- CHECK-NEXT: if true
-- CHECK-NEXT: return value x(0)
-- CHECK-NEXT: return value (subprogram 3(x(0 downto 0)) xor subprogram 3(x(-1 downto 0))) : type 11
-- CHECK-NEXT: subprogram 6: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 9 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x as type 10(0)
-- CHECK-NEXT: return value (subprogram 4(x as type 10(1 downto 1)) xor subprogram 5(x as type 10(0 downto 0))) : type 11
-- CHECK-NEXT: subprogram 7: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 10 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x(0)
-- CHECK-NEXT: return value (subprogram 4(x(1 downto 1)) xor subprogram 5(x(0 downto 0))) : type 11
-- CHECK-NEXT: subprogram 8: function work.top(rtl).parity[std.standard.bit_vector return std.standard.bit] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: return value x(0)
-- CHECK-NEXT: return value (subprogram 6(x(3 downto 2)) xor subprogram 7(x(1 downto 0))) : type 11
-- FILE: t.vhd
package math is
  function factorial(n : natural) return positive;
  function odd(n : natural) return boolean;
end package;
package body math is
  function even(n : natural) return boolean is
  begin
    if n = 0 then
      return true;
    end if;
    return odd(n - 1);
  end function;
  function odd(n : natural) return boolean is
  begin
    if n = 0 then
      return false;
    end if;
    return even(n - 1);
  end function;
  function factorial(n : natural) return positive is
  begin
    if n < 2 then
      return 1;
    end if;
    return n * factorial(n - 1);
  end function;
end package body;
use work.math.all;
entity top is
  port (n : in natural; v : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  function parity(x : bit_vector) return bit is
    alias y : bit_vector(x'length - 1 downto 0) is x;
  begin
    if y'length = 1 then
      return y(0);
    end if;
    return parity(y(y'high downto y'length / 2)) xor parity(y(y'length / 2 - 1 downto 0));
  end function;
  signal q : integer;
  signal o : boolean;
  signal p : bit;
begin
  q <= factorial(n);
  o <= odd(n);
  p <= parity(v);
end architecture;
