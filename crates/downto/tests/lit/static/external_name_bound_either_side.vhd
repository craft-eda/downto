-- The subtype of an external name is as static as the least static part of
-- its bounds, whichever side it is on: globally static where one depends
-- on a generic (LRM 8.7, 9.4.2, 9.4.3 i).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK:   alias right : unknown subtype global
-- CHECK:   alias left : unknown subtype global
-- CHECK:   alias inner : unknown subtype global
-- CHECK:   constant r : global subtype local
-- CHECK:   constant l : global subtype local
-- CHECK:   constant i : global subtype local
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : integer := 3);
end entity;
architecture a of e is
  function f(x : integer) return integer is
  begin
    return x;
  end function;
  alias right is <<signal ^.s : bit_vector(0 to f(g))>>;
  alias left is <<signal ^.s : bit_vector(f(g) to 7)>>;
  alias inner is <<signal ^.s : bit_vector(0 to (1 + f(3)) - 1)>>;
  constant r : integer := right'length;
  constant l : integer := left'length;
  constant i : integer := inner'length;
begin
end architecture;
