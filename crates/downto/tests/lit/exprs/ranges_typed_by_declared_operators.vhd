-- A declared operator gives a bound of a discrete range its own result type,
-- whatever its operands are (LRM 4.5.2, 5.3.2.2, 12.5): the bounds are of
-- INTEGER, for record elements, simple names, vectors and aliases of
-- functions alike, and none is of the type of its operands. What reads them
-- is checked: b takes no INTEGER.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[DT
-- CHECK: : error[DT0302]: expression of type integer where type bit is required
-- CHECK-NOT: error[DT
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type color is (red, green, blue);
  type vec is array (natural range <>) of bit;
  type rec is record c : color; v : vec(0 to 1); n : natural; end record;
  constant r : rec := (c => blue, v => "11", n => 1);
  constant k : color := green;
  function "-"(l : color; r : integer) return integer is
  begin return color'pos(l) - r; end function;
  function "-"(l : color) return integer is
  begin return color'pos(l); end function;
  function "+"(l : color; r : integer) return color is
  begin return color'val(color'pos(l) + r - 2); end function;
  function "*"(l, r : vec) return integer is
  begin return l'length + r'length; end function;
  function place(l : color) return integer is
  begin return color'pos(l); end function;
  alias "abs" is place [color return integer];
  -- Another type for the operation on two integers does not take their
  -- predefined one away: the other bound tells which is meant.
  function "-"(l, r : integer) return boolean is
  begin return l > r; end function;
  type t is array (r.c - 1 to 5) of bit;
  type s is array (k - 1 to 5) of bit;
  type q is array (0 to r.v * r.v) of bit;
  type u is array (0 to -r.c) of bit;
  type w is array (r.c + 1 to blue) of bit;
  type x is array (0 to abs r.c) of bit;
  type y is array (r.n - 1 to 5) of bit;
  type z is range 0 to 7 - 1;
begin
  g : for i in r.c - 1 to 5 generate end generate;
  h : for i in 0 to r.v * r.v generate end generate;
  process
    variable n : integer;
    variable c : color;
    variable b : bit;
  begin
    for i in r.c - 1 to 5 loop n := i; end loop;
    for i in k - 1 to 5 loop n := i; end loop;
    for i in 0 to r.v * r.v loop n := i; end loop;
    for i in r.c + 1 to blue loop c := i; end loop;
    for i in r.c - 1 to 5 loop b := i; end loop;
    wait;
  end process;
end architecture;
