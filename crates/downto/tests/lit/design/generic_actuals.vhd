-- What the generic types, subprograms and packages of an instance denote, and
-- the types of the objects made of them (DS-3, LRM 6.5.3 to 6.5.5, 14.3.3). A
-- subprogram is a declaration, named with its signature, or a predefined
-- operation of a type; a generic with the default `<>` denotes the one
-- visible at the instance (LRM 6.5.6.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.unit_g(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: byte = std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic item_t : type is type 2 at
-- CHECK-NEXT: generic choose : subprogram is work.ops.pick[std.standard.bit_vector, std.standard.bit_vector return std.standard.bit_vector] at
-- CHECK-NEXT: generic less : subprogram is predefined binary Lt of std.standard.bit_vector at
-- CHECK-NEXT: generic "=" : subprogram is predefined binary Eq of std.standard.bit_vector at
-- CHECK-NEXT: generic c : package is work.count3 at
-- CHECK-NEXT: generic init : type 2 = "00001111" (7 downto 0) at
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: signal r : type 2, unresolved = "00001111" (7 downto 0) at
-- CHECK-NEXT: constant k : type 3 = 4 at
-- CHECK: unit 1: work.unit_g(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic item_t : type is type 0 at
-- CHECK-NEXT: generic choose : subprogram is work.top(rtl).least[std.standard.integer, std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: generic less : subprogram is predefined binary Lt of std.standard.integer at
-- CHECK-NEXT: generic "=" : subprogram is predefined binary Eq of std.standard.integer at
-- CHECK-NEXT: generic c : package is work.top(rtl).count9 at
-- CHECK-NEXT: generic init : type 0 = 5 at
-- CHECK-NEXT: port d : in type 0, unresolved at
-- CHECK-NEXT: signal r : type 0, unresolved = 5 at
-- CHECK-NEXT: constant k : type 1 = 10 at
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: byte = std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: signal b : type 2, unresolved at
-- CHECK-NEXT: signal n : type 0, unresolved at
-- CHECK-NEXT: constant start of work.top(rtl).count9 : type 3 = 9 at
-- CHECK-NEXT: constant next_one of work.top(rtl).count9 : type 3 = 10 at
-- CHECK-NEXT: instance bytes in block 0: unit 0 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: instance numbers in block 0: unit 1 at
-- CHECK-NEXT: port 0 => n
-- FILE: t.vhd
package counter is
  generic (
    start : integer);
  constant next_one : integer := start + 1;
end package;
package count3 is new work.counter generic map (start => 3);
package ops is
  function pick (l, r : bit_vector) return bit_vector;
end package;
package body ops is
  function pick (l, r : bit_vector) return bit_vector is
  begin
    return l;
  end function;
end package body;
entity unit_g is
  generic (
    type item_t;
    function choose (l, r : item_t) return item_t;
    function less (l, r : item_t) return boolean;
    function "=" (l, r : item_t) return boolean is <>;
    package c is new work.counter generic map (<>);
    init : item_t);
  port (
    d : in item_t);
end entity;
architecture rtl of unit_g is
  signal r : item_t := init;
  constant k : integer := c.next_one;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  subtype byte is bit_vector(7 downto 0);
  signal b : byte;
  signal n : natural;
  function least (l, r : integer) return integer is
  begin
    return l;
  end function;
  package count9 is new work.counter generic map (start => 9);
begin
  bytes : entity work.unit_g
    generic map (item_t => byte, choose => work.ops.pick, less => "<", c => work.count3, init => x"0f")
    port map (d => b);
  numbers : entity work.unit_g
    generic map (item_t => natural, choose => least, less => "<", c => count9, init => 5)
    port map (d => n);
end architecture;
