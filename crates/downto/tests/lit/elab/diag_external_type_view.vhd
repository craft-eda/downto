-- The subtype indication of an external name gives the view of its object
-- (LRM 8.7). Its base type must be the base type of the object; a scalar
-- view must have the bounds and direction of the object's subtype; a
-- composite view must have a matching element for every element of the
-- object (LRM 9.2.3), so a shorter view is an error. A longer view leaves
-- elements of its own matching none, which the text allows, and is a
-- warning. A view of other bounds with the same length, an unconstrained
-- view and a view of a record of the object's type are accepted.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     signal data : bit_vector(7 downto 0)
-- CHECK-NEXT:     signal n : natural
-- CHECK-NEXT:     signal r : pair
-- CHECK-NEXT:     signal w : vect(0 to 3)
-- CHECK-NEXT:     signal m : integer range 0 to 9
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     external signal .top.u.data : vect(7 downto 0) -> ?
-- CHECK-NEXT:     external signal .top.u.r : other_pair -> ?
-- CHECK-NEXT:     external signal .top.u.n : integer -> ?
-- CHECK-NEXT:     external signal .top.u.m : integer range 9 downto 0 -> ?
-- CHECK-NEXT:     external signal .top.u.data : bit_vector(3 downto 0) -> ?
-- CHECK-NEXT:     external signal .top.u.w : vect(0 to 7) -> :top:u:w
-- CHECK-NEXT:     external signal .top.u.n : natural -> :top:u:n
-- CHECK-NEXT:     external signal .top.u.m : integer range 0 to 9 -> :top:u:m
-- CHECK-NEXT:     external signal .top.u.data : bit_vector(0 to 7) -> :top:u:data
-- CHECK-NEXT:     external signal .top.u.w : vect -> :top:u:w
-- CHECK-NEXT:     external signal .top.u.r : pair -> :top:u:r
-- CHECK-NEXT: t.vhd:595..638: error[DT0463]: the subtype vect(7 downto 0) of the external name is not of the type of data at :top:u:data, bit_vector(7 downto 0) (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:666..700: error[DT0463]: the subtype other_pair of the external name is not of the type of r at :top:u:r, pair (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:729..760: error[DT0464]: the external name views n at :top:u:n with the scalar subtype integer, whose bounds or direction differ from those of its subtype natural (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:792..840: error[DT0464]: the external name views m at :top:u:m with the scalar subtype integer range 9 downto 0, whose bounds or direction differ from those of its subtype integer range 0 to 9 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:863..912: error[DT0464]: the external name views data at :top:u:data with 4 elements where it has 8: some of its elements have no matching element in the view (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:934..970: warning[DT0466]: the external name views :top:u:w with 8 elements where the object has 4: the elements beyond those of the object match none (LRM 8.7, 9.2.3) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package types is
  type pair is record
    a : bit;
    b : integer;
  end record;
  type other_pair is record
    a : bit;
    b : integer;
  end record;
  type vect is array (natural range <>) of bit;
end package;
use work.types.all;
entity leaf is
end entity;
architecture a of leaf is
  signal data : bit_vector(7 downto 0);
  signal n : natural;
  signal r : pair;
  signal w : vect(0 to 3);
  signal m : integer range 0 to 9;
begin
end architecture;
use work.types.all;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  b : block
    alias other_base is << signal .top.u.data : vect(7 downto 0) >>;
    alias other_record is << signal .top.u.r : other_pair >>;
    alias scalar_bounds is << signal .top.u.n : integer >>;
    alias scalar_direction is << signal .top.u.m : integer range 9 downto 0 >>;
    alias shorter is << signal .top.u.data : bit_vector(3 downto 0) >>;
    alias longer is << signal .top.u.w : vect(0 to 7) >>;
    alias ok_scalar is << signal .top.u.n : natural >>;
    alias ok_range is << signal .top.u.m : integer range 0 to 9 >>;
    alias ok_slide is << signal .top.u.data : bit_vector(0 to 7) >>;
    alias ok_open is << signal .top.u.w : vect >>;
    alias ok_record is << signal .top.u.r : pair >>;
  begin
  end block;
end architecture;
