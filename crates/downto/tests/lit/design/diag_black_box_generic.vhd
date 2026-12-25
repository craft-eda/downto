-- A generic of a black box without a value cites the error in the actual, or
-- at the instance where it has none (DS-6, DS-12, LRM 6.5.6.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 3: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic w: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:a)
-- CHECK-NEXT: unknown 1: the subtype of port d of component box: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:a)
-- CHECK-NEXT: unknown 2: the value of generic c: error, DT0351 at t.vhd:{{[0-9.]+}}: generic c has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: instance a in block 0: black box work.top(rtl).box at
-- CHECK-NEXT: generic t : type is type 1
-- CHECK-NEXT: generic w : type 3 = unknown 0
-- CHECK-NEXT: generic c : type 1 = '1'
-- CHECK-NEXT: port d : in unknown 1
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance b in block 0: black box work.top(rtl).box at
-- CHECK-NEXT: generic t : type is type 1
-- CHECK-NEXT: generic w : type 3 = 2
-- CHECK-NEXT: generic c : unknown 2 = unknown 2
-- CHECK-NEXT: port d : in type 2
-- CHECK-NEXT: port 0 => s
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  component box is
    generic (
      type t;
      w : positive;
      c : t);
    port (
      d : in bit_vector(w - 1 downto 0));
  end component;
  signal s : bit_vector(1 downto 0);
begin
  a : box generic map (t => bit, w => 0, c => '1') port map (d => s);
  b : box generic map (t => bit, w => 2) port map (d => s);
end architecture;
