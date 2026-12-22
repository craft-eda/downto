-- A slice actual has the bounds of its discrete range, which must have
-- the direction of the prefix's index range and, unless the slice is null,
-- lie in it (LRM 8.5); an index of an indexed actual must lie in the index
-- range (8.4). The prefix may depend on a generic of the instantiating
-- block. DT0406 marks each fault at the range or index, and the port left
-- unconstrained by the faulty slice stays unknown.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   m: work.mid(a)
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     signal s : bit_vector(2 downto 0)
-- CHECK-NEXT:     signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:     ok_slice: work.leaf(a)
-- CHECK-NEXT:       generic w : natural = 1
-- CHECK-NEXT:       port x : in bit_vector(1 downto 0)
-- CHECK-NEXT:       port y : in bit_vector(2 downto 1)
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT:     ok_null: work.leaf(a)
-- CHECK-NEXT:       generic w : natural = 1
-- CHECK-NEXT:       port x : in bit_vector(1 downto 0)
-- CHECK-NEXT:       port y : in bit_vector(5 downto 6)
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT:     bad_range: work.leaf(a)
-- CHECK-NEXT:       generic w : natural = 3
-- CHECK-NEXT:       port x : in bit_vector(3 downto 0)
-- CHECK-NEXT:       port y : in ?
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT:     bad_index: work.leaf(a)
-- CHECK-NEXT:       generic w : natural = 1
-- CHECK-NEXT:       port x : in bit_vector(1 downto 0)
-- CHECK-NEXT:       port y : in bit_vector(2 downto 0)
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT:     bad_static: work.leaf(a)
-- CHECK-NEXT:       generic w : natural = 3
-- CHECK-NEXT:       port x : in bit_vector(3 downto 0)
-- CHECK-NEXT:       port y : in ?
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT: t.vhd:635..645: error[DT0406]: slice 3 downto 0 is outside the index range 2 downto 0 (in instance :top:m:bad_range)
-- CHECK-NEXT: t.vhd:655..661: error[DT0406]: slice 0 to 1 is ascending, but its prefix has the index range 2 downto 0 (in instance :top:m:bad_range)
-- CHECK-NEXT: t.vhd:757..758: error[DT0406]: index 3 is outside the index range 2 downto 0 (in instance :top:m:bad_index)
-- CHECK-NEXT: t.vhd:837..847: error[DT0406]: slice 7 downto 4 is outside the index range 3 downto 0 (in instance :top:m:bad_static)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : natural);
  port (
    x : in bit_vector(w downto 0);
    y : in bit_vector;
    z : in bit := '0');
end entity;
architecture a of leaf is
begin
end architecture;
entity mid is
  generic (n : natural := 3);
end entity;
architecture a of mid is
  signal s : bit_vector(n - 1 downto 0);
  signal s4 : bit_vector(3 downto 0);
begin
  ok_slice : entity work.leaf generic map (1) port map (x => s(1 downto 0), y => s(n - 1 downto 1), z => s(n - 1));
  ok_null : entity work.leaf generic map (1) port map (x => s(1 downto 0), y => s(5 downto 6));
  bad_range : entity work.leaf generic map (n) port map (x => s(n downto 0), y => s(0 to 1));
  bad_index : entity work.leaf generic map (1) port map (x => s(1 downto 0), y => s, z => s(n));
  bad_static : entity work.leaf generic map (3) port map (x => s4, y => s4(7 downto 4));
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  m : entity work.mid;
end architecture;
