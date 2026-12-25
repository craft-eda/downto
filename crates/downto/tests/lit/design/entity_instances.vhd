-- The associations of an instance follow the ports of its unit: with a whole
-- object, a slice, an element, a record element, a value, or nothing (DS-6,
-- LRM 6.5.7.1, 8). A composite constant is named; a value belongs to the
-- subtype of the port. Instances that agree in generics and port subtypes
-- share a unit (DS-2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: generic w : type 0 = 8 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port en : in type 2, unresolved = '1' at
-- CHECK-NEXT: port q : out type 3, unresolved at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: generic w : type 0 = 4 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port en : in type 2, unresolved = '1' at
-- CHECK-NEXT: port q : out type 3, unresolved at
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 4: pair_t = work.types.pair_t record (lo : type 3; hi : type 3)
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range 0 to 7) of type 1
-- CHECK-NEXT: type 6: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range 7 downto 4) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: port q : out type 2, unresolved at
-- CHECK-NEXT: constant ones : type 2 = "11111111" (7 downto 0) at
-- CHECK-NEXT: signal p : type 4, unresolved at
-- CHECK-NEXT: signal m : type 5, unresolved at
-- CHECK-NEXT: instance whole in block 0: unit 0 at
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => '0'
-- CHECK-NEXT: port 2 => q
-- CHECK-NEXT: instance parts in block 0: unit 1 at
-- CHECK-NEXT: port 0 => d(7 downto 4)
-- CHECK-NEXT: port 1 => d(0)
-- CHECK-NEXT: port 2 => p.lo
-- CHECK-NEXT: instance same in block 0: unit 1 at
-- CHECK-NEXT: port 0 => p.hi
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: instance fixed in block 0: unit 0 at
-- CHECK-NEXT: port 0 => ones
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => m
-- CHECK-NEXT: instance value in block 0: unit 1 at
-- CHECK-NEXT: port 0 => "1001" (3 downto 0)
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- FILE: t.vhd
package types is
  type pair_t is record
    lo : bit_vector(3 downto 0);
    hi : bit_vector(3 downto 0);
  end record;
end package;
entity leaf is
  generic (
    w : positive := 4);
  port (
    d  : in bit_vector(w - 1 downto 0);
    en : in bit := '1';
    q  : out bit_vector(w - 1 downto 0));
end entity;
architecture rtl of leaf is
begin
end architecture;
use work.types.all;
entity top is
  port (
    d : in bit_vector(7 downto 0);
    q : out bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  constant ones : bit_vector(7 downto 0) := x"ff";
  signal p : pair_t;
  signal m : bit_vector(0 to 7);
begin
  whole : entity work.leaf generic map (w => 8) port map (d, '0', q);
  parts : entity work.leaf port map (d => d(7 downto 4), en => d(0), q => p.lo);
  same  : entity work.leaf generic map (4) port map (d => p.hi, en => open, q => open);
  fixed : entity work.leaf generic map (8) port map (d => ones, q => m);
  value : entity work.leaf port map (d => "10" & "01");
end architecture;
