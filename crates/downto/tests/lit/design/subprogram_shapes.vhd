-- Calls share a callee unless its parameters take other subtypes from them, or
-- an argument on whose value a declared subtype or a loop depends has another
-- value, or none before the design runs (DS-10). The value is handed on to the
-- callees it shapes in turn. One that only a slice, an aggregate or another
-- expression reads makes no callee of its own.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 1 to 2) of type 1
-- CHECK-NEXT: type 5: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 8: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 2 downto 0) of type 1
-- CHECK-NEXT: type 10: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 0 range (size - 1) downto 0) of type 1
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port w : in type 3, unresolved at
-- CHECK-NEXT: signal a : type 0, unresolved at
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: signal c : type 0, unresolved at
-- CHECK-NEXT: signal d : type 0, unresolved at
-- CHECK-NEXT: signal e : type 4, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v, w, i at
-- CHECK-NEXT: a <= ((((subprogram 0(v, 1) + subprogram 0(v, 2)) + subprogram 1(w, i)) + subprogram 2(v(i downto 0), 1)) + subprogram 2(v(i downto 1), i)) : type 6
-- CHECK-NEXT: process in block 0: assignment on i, a at
-- CHECK-NEXT: b <= (((subprogram 3(i, 3) + subprogram 3(a, 3)) + subprogram 4(i, 4)) + subprogram 5(i, i)) : type 6
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: c <= ((subprogram 6(i, 2, 7) + subprogram 6(i, 2, i)) + subprogram 7(i, i, 1)) : type 6
-- CHECK-NEXT: process in block 0: assignment on v(0) at
-- CHECK-NEXT: e <= subprogram 8(v(0), 2) as type 4
-- CHECK-NEXT: subprogram 0: function work.top(rtl).plain[std.standard.bit_vector, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: parameter amount : constant in type 0 at
-- CHECK-NEXT: return value (amount + 4) : type 6
-- CHECK-NEXT: subprogram 1: function work.top(rtl).plain[std.standard.bit_vector, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NEXT: parameter amount : constant in type 0 at
-- CHECK-NEXT: return value (amount + 4) : type 6
-- CHECK-NEXT: subprogram 2: function work.top(rtl).plain[std.standard.bit_vector, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 8 at
-- CHECK-NEXT: parameter amount : constant in type 0 at
-- CHECK-NEXT: return value (amount + x'length) : type 6
-- CHECK-NEXT: subprogram 3: function work.top(rtl).sized[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter size : constant in type 0 = 3 at
-- CHECK-NEXT: variable y : type 9 at
-- CHECK-NEXT: for k : type 6 in 2 downto 0 loop at
-- CHECK-NEXT: y(k) := type 1'val(((x / (2 ** k)) mod 2)) : type 10
-- CHECK-NEXT: return value 3
-- CHECK-NEXT: subprogram 4: function work.top(rtl).sized[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter size : constant in type 0 = 4 at
-- CHECK-NEXT: variable y : type 2 at
-- CHECK-NEXT: for k : type 6 in 3 downto 0 loop at
-- CHECK-NEXT: y(k) := type 1'val(((x / (2 ** k)) mod 2)) : type 10
-- CHECK-NEXT: return value 4
-- CHECK-NEXT: subprogram 5: function work.top(rtl).sized[std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter size : constant in type 0 at
-- CHECK-NEXT: variable y : type 11 at
-- CHECK-NEXT: for k : type 6 in y'range(1) loop at
-- CHECK-NEXT: y(k) := type 1'val(((x / (2 ** k)) mod 2)) : type 10
-- CHECK-NEXT: return value y'length : type 6
-- CHECK-NEXT: subprogram 6: function work.top(rtl).through[std.standard.integer, std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter bits : constant in type 0 = 2 at
-- CHECK-NEXT: parameter other : constant in type 0 at
-- CHECK-NEXT: return value (subprogram 3(x, 3) + other) : type 6
-- CHECK-NEXT: subprogram 7: function work.top(rtl).through[std.standard.integer, std.standard.integer, std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: parameter bits : constant in type 0 at
-- CHECK-NEXT: parameter other : constant in type 0 at
-- CHECK-NEXT: return value (subprogram 5(x, (bits + 1)) + other) : type 6
-- CHECK-NEXT: subprogram 8: function work.top(rtl).filled[std.standard.bit, std.standard.integer return std.standard.bit_vector] return type 8 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: parameter size : constant in type 0 at
-- CHECK-NEXT: return value (1 to size => x) : type 7
-- FILE: t.vhd
entity top is
  port (i : in natural; v : in bit_vector(3 downto 0); w : in bit_vector(0 to 3));
end entity;
architecture rtl of top is
  function plain(x : bit_vector; amount : natural) return natural is
  begin
    return amount + x'length;
  end function;
  function filled(x : bit; size : natural) return bit_vector is
  begin
    return (1 to size => x);
  end function;
  function sized(x : natural; size : natural) return natural is
    variable y : bit_vector(size - 1 downto 0);
  begin
    for k in y'range loop
      y(k) := bit'val(x / 2 ** k mod 2);
    end loop;
    return y'length;
  end function;
  function through(x : natural; bits : natural; other : natural) return natural is
  begin
    return sized(x, bits + 1) + other;
  end function;
  signal a, b, c, d : natural;
  signal e : bit_vector(1 to 2);
begin
  a <= plain(v, 1) + plain(v, 2) + plain(w, i) + plain(v(i downto 0), 1) + plain(v(i downto 1), i);
  b <= sized(i, 3) + sized(a, 3) + sized(i, 4) + sized(i, i);
  c <= through(i, 2, 7) + through(i, 2, i) + through(i, i, 1);
  e <= filled(v(0), 2);
end architecture;
