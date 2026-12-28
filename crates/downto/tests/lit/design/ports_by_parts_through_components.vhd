-- Where a component stands between the instance and the entity, a part of the
-- port of the component is the part of the port of the entity at the same
-- positions from the left (LRM 9.2.3), and a conversion takes the port with the
-- index ranges of the component, which a type conversion before it gives.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 0 to 1) of type 0
-- CHECK-NEXT: type 3: std.standard.integer range 3 downto 0
-- CHECK-NEXT: type 4: nibble = work.p.nibble array (type 3 range 3 downto 0) of type 0
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 1 to 4) of type 0
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK: instance x in block 0: unit 0 [component work.top(rtl).leaf] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0(3) => a
-- CHECK-NEXT: port 0(1 downto 0) => v
-- CHECK-NEXT: port 0(2) => '1'
-- CHECK-NEXT: subprogram 0(type 6(port 1)) => n
-- CHECK-NEXT: subprogram 1(port 2) => l
-- CHECK-NEXT: instance y in block 0: black box work.top(rtl).box at t.vhd:{{[0-9.]+}}
-- CHECK: port 0(1) => a
-- CHECK-NEXT: port 0(0) => '0'
-- CHECK-NEXT: subprogram 0(port 1) => k
-- CHECK-NEXT: subprogram 0: function work.p.swap[std.standard.bit_vector return work.p.nibble] return type 4 at t.vhd:{{[0-9.]+}}
-- CHECK: subprogram 1: function work.p.swap[std.standard.bit_vector return work.p.nibble] return type 4 at t.vhd:{{[0-9.]+}}
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type nibble is array (3 downto 0) of bit;
  function swap (v : bit_vector) return nibble;
end package;
package body p is
  function swap (v : bit_vector) return nibble is
  begin
    return nibble(v);
  end function;
end package body;
entity leaf is
  port (d : in bit_vector(3 downto 0); q, z : out bit_vector(3 downto 0));
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit_vector(0 to 3); q : out bit_vector(1 to 4); z : out bit_vector(3 downto 0));
  end component;
  component box is
    port (d : in bit_vector(0 to 1); q : out bit_vector(1 to 4));
  end component;
  signal a : bit;
  signal v : bit_vector(0 to 1);
  signal n, k, l : nibble;
begin
  x : leaf port map (d(0) => a, d(2 to 3) => v, d(1) => '1', swap(q) => n, swap(z) => l);
  y : box port map (d(1) => a, d(0) => '0', swap(q) => k);
end architecture;
