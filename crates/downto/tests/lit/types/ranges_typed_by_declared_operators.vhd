-- A declared operator gives a bound of a discrete range its own result type,
-- whatever its operands are (LRM 4.5.2, 5.3.2.2, 12.5): record elements,
-- simple names and vectors have bounds of INTEGER here, by operators and by
-- an alias of a function. Only "+" gives COLOR. A declared "-" of two integers
-- does not take their predefined one away, which the other bound asks for, and
-- with a declared "/" of two integers the literals of a bound may be of either
-- type, which makes it INTEGER both ways.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK:   type work.e(a).t : array (r.c - 1 to 5 : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).s : array (k - 1 to 5 : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).q : array (0 to r.v * r.v : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).u : array (0 to -r.c : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).w : array (r.c + 1 to blue : work.e(a).color) of std.standard.bit
-- CHECK:   type work.e(a).x : array (0 to abs r.c : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).y : array (r.n - 1 to 5 : std.standard.integer) of std.standard.bit
-- CHECK:   type work.e(a).z : integer range 0 to 7 - 1
-- CHECK:   type work.e(a).o : array (8 / 2 to 5 : std.standard.integer) of std.standard.bit
-- CHECK:   generate-parameter work.e(a).g.i : std.standard.integer
-- CHECK:   generate-parameter work.e(a).h.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : work.e(a).color
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK-NOT: error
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
  function "/"(l, r : integer) return integer is
  begin return l; end function;
  type o is array (8 / 2 to 5) of bit;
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
    for i in r.c - 1 to 5 loop null; end loop;
    wait;
  end process;
end architecture;
