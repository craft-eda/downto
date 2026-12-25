-- An instance of a component bound to no design entity keeps the generics and
-- ports of the component, with their defaults, and its port map (DS-6, LRM
-- 6.8, 14.5.4). An open index range of a port is that of its actual (LRM
-- 5.3.2.2), and the default then has its own.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: std.standard.integer range 0 to 15
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: type 4: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 5: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 6: std.standard.string array (type 4 range 1 to 4) of type 5
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 1 range 0 to 1) of type 2
-- CHECK-NEXT: signal a : type 0, unresolved at
-- CHECK-NEXT: signal q : type 3, unresolved at
-- CHECK-NEXT: instance mem in block 0: black box work.p.ram at
-- CHECK-NEXT: generic depth : type 4 = 16
-- CHECK-NEXT: generic width : type 4 = 8
-- CHECK-NEXT: generic init : type 6 = "none" (1 to 4)
-- CHECK-NEXT: port addr : in type 0
-- CHECK-NEXT: port we : in type 2 = '0'
-- CHECK-NEXT: port tie : inout type 3 = "11111111" (7 downto 0)
-- CHECK-NEXT: port dout : out type 3
-- CHECK-NEXT: port mask : in type 7 = "0101" (0 to 3)
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: port 3 => q
-- CHECK-NEXT: port 4 => "11" (0 to 1)
-- CHECK-NEXT: instance see in block 0: black box work.top(rtl).probe at
-- FILE: t.vhd
package p is
  type word_vector is array (natural range <>) of bit_vector;
  component ram is
    generic (
      depth : positive;
      width : positive := 8;
      init  : string := "none");
    port (
      addr : in integer range 0 to depth - 1;
      we   : in bit := '0';
      tie  : inout bit_vector(width - 1 downto 0) := (others => '1');
      dout : out bit_vector(width - 1 downto 0);
      mask : in bit_vector := "0101");
  end component;
end package;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  component probe is
  end component;
  signal a : integer range 0 to 15;
  signal q : bit_vector(7 downto 0);
begin
  mem : ram generic map (depth => 16) port map (addr => a, dout => q, mask => "11");
  see : probe;
end architecture;
