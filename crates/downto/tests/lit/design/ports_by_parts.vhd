-- A port associated by its parts has one connection for each association, in the
-- order of the source, with the part of the port by record element, index values
-- and slice, and its actual (DS-7, LRM 6.5.7.1). A slice of a slice, or an element
-- of one, is that part alone. A value belongs to the subtype of the part.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 4: rec = work.p.rec record (a : type 1; v : type 2)
-- CHECK-NEXT: type 5: recs = work.p.recs array (type 3 range 0 to 1) of type 4
-- CHECK-NEXT: type 6: std.standard.integer range 2 downto 1
-- CHECK-NEXT: type 7: matrix = work.p.matrix array (type 3 range 0 to 1, type 6 range 2 downto 1) of type 1
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range 5 to 7) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 1 to 4) of type 1
-- CHECK: port o : in type 8, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 5: rec = work.p.rec record (a : type 0; v : type 4)
-- CHECK-NEXT: type 6: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 1 range 3 downto 1) of type 0
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 1 range 0 to 1) of type 0
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 1 range 2 to 3) of type 0
-- CHECK: port x : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0(0) => a
-- CHECK-NEXT: port 0(1) => b
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance i in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0(0) => a
-- CHECK-NEXT: port 0(3) => (a and b) : type 6
-- CHECK-NEXT: port 0(2 downto 1) => v2
-- CHECK-NEXT: port 1(1).1(3 downto 1) => "101" (3 downto 1)
-- CHECK-NEXT: port 1(1).1(0) => v2(1)
-- CHECK-NEXT: port 1(1).0 => '1'
-- CHECK-NEXT: port 1(0) => e
-- CHECK-NEXT: port 2(0, 2) => a
-- CHECK-NEXT: port 2(1, 1) => b
-- CHECK-NEXT: port 2(1, 2) => a
-- CHECK-NEXT: port 2(0, 1) => b
-- CHECK-NEXT: port 3(6) => a
-- CHECK-NEXT: port 3(5) => b
-- CHECK-NEXT: port 3(7) => (a or b) : type 6
-- CHECK-NEXT: port 4(3 to 4) => v4(0 to 1)
-- CHECK-NEXT: port 4(1 to 2) => v4(2 to 3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type rec is record a : bit; v : bit_vector(3 downto 0); end record;
  type recs is array (0 to 1) of rec;
  type matrix is array (0 to 1, 2 downto 1) of bit;
end package;
use work.p.all;
entity leaf is
  port (d : in bit_vector(3 downto 0); r : in recs; m : in matrix; o : in bit_vector; q : out bit_vector(1 to 4));
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal a, b : bit;
  signal v2 : bit_vector(1 downto 0);
  signal v4 : bit_vector(0 to 3);
  signal e : rec;
begin
  i : entity work.leaf
    port map (
      d(0) => a, d(3) => a and b, d(2 downto 1) => v2,
      r(1).v(3 downto 1) => "101", r(1).v(0) => v2(1), r(1).a => '1', r(0) => e,
      m(0, 2) => a, m(1, 1) => b, m(1, 2) => a, m(0, 1) => b,
      o(5 to 7)(6 to 7)(6) => a, o(5) => b, o(7) => inertial a or b,
      q(2 to 4)(3 to 4) => v4(0 to 1), q(1 to 2) => v4(2 to 3));
  g : block
    port (x : in bit_vector(1 downto 0); y : out bit);
    port map (x(0) => a, x(1) => b, y => open);
  begin
  end block;
end architecture;
