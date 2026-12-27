-- A subtype declared in a for generate statement has the bounds of its own
-- block, also where an expression takes it from a function result, a type
-- conversion, a qualified expression or an attribute (DS-3, DS-9, LRM 11.8,
-- 14.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 4: t = std.standard.bit_vector array (type 3 range 1 downto 0) of type 0
-- CHECK-NEXT: type 5: small = std.standard.integer range 0 to 1
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 3 range 1 downto 0) of type 0
-- CHECK-NEXT: type 7: t = std.standard.bit_vector array (type 3 range 2 downto 0) of type 0
-- CHECK-NEXT: type 8: small = std.standard.integer range 0 to 2
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 3 range 2 downto 0) of type 0
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port n : in type 1, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 2 = 1 at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK-NEXT: signal u : type 4, unresolved at
-- CHECK-NEXT: signal m : type 5, unresolved at
-- CHECK-NEXT: signal l : type 1, unresolved at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 2 = 2 at
-- CHECK-NEXT: signal s : type 7, unresolved at
-- CHECK-NEXT: signal u : type 7, unresolved at
-- CHECK-NEXT: signal m : type 8, unresolved at
-- CHECK-NEXT: signal l : type 1, unresolved at
-- CHECK-NEXT: process in block 1: assignment on a at
-- CHECK-NEXT: s <= subprogram 0(a) : type 4
-- CHECK-NEXT: process in block 1: assignment on s at
-- CHECK-NEXT: u <= type 4'(s) : type 4
-- CHECK-NEXT: process in block 1: assignment on n at
-- CHECK-NEXT: m <= type 5'(n) : type 5
-- CHECK-NEXT: process in block 1: assignment on n at
-- CHECK-NEXT: l <= type 5'pos(n) : type 2
-- CHECK-NEXT: process in block 2: assignment on a at
-- CHECK-NEXT: s <= subprogram 1(a) : type 7
-- CHECK-NEXT: process in block 2: assignment on s at
-- CHECK-NEXT: u <= type 7'(s) : type 7
-- CHECK-NEXT: process in block 2: assignment on n at
-- CHECK-NEXT: m <= type 8'(n) : type 8
-- CHECK-NEXT: process in block 2: assignment on n at
-- CHECK-NEXT: l <= type 8'pos(n) : type 2
-- CHECK-NEXT: subprogram 0: function work.top(rtl).g.f[std.standard.bit return std.standard.bit_vector] return type 4 in block 1 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: return value (others => x) : type 6
-- CHECK-NEXT: subprogram 1: function work.top(rtl).g.f[std.standard.bit return std.standard.bit_vector] return type 7 in block 2 at
-- CHECK-NEXT: parameter x : constant in type 0 at
-- CHECK-NEXT: return value (others => x) : type 9
-- FILE: t.vhd
entity top is
  port (a : in bit; n : in integer);
end entity;
architecture rtl of top is
begin
  g : for i in 1 to 2 generate
    subtype t is bit_vector(i downto 0);
    subtype small is integer range 0 to i;
    function f(x : bit) return t is
    begin
      return (others => x);
    end function;
    signal s, u : t;
    signal m : small;
    signal l : integer;
  begin
    s <= f(a);
    u <= t'(s);
    m <= small'(n);
    l <= small'pos(n);
  end generate;
end architecture;
