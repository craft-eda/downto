-- The uninstantiated package of an instance or of an interface package is
-- visible from the end of its declaration on (LRM 12.3), also in every region
-- within the scope that follows (LRM 12.2). A package inside another one, a
-- package body and an interface package can each name one declared before
-- them (LRM 4.9, 6.5.5), also through an instance that stands between the
-- declaration and the body of the package (LRM 12.3 f): none of them is
-- inside the declaration it names, so each is followed to its end.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant in_body : integer = 13
-- CHECK-NEXT: constant in_nested : integer = 15
-- CHECK-NEXT: constant in_generic : integer = 12
-- CHECK-NEXT: constant in_own_body : integer = 16
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity top is
  generic (n : integer := 3);
end entity;
architecture a of top is
  package early is
    generic (k : integer := 1);
    constant c : integer := k + 10;
  end package;
  -- A nested package has a sibling, and one before the package around it.
  package outer is
    generic (z : integer := 1);
    package sibling is
      generic (y : integer := 1);
      constant c : integer := y + z;
    end package;
    package nested is
      generic (w : integer := 1);
      package e is new early generic map (k => w);
      package s is new sibling generic map (y => e.c);
      constant c : integer := s.c;
    end package;
    -- An interface package names a package of the same declarative part.
    package takes is
      generic (package q is new sibling generic map (<>));
      constant c : integer := q.c;
    end package;
    function f return integer;
  end package;
  package between is new outer generic map (z => n);
  -- The body names packages of its own declaration, and one of an instance.
  package body outer is
    package e is new early generic map (k => z);
    package s is new sibling generic map (y => e.c);
    package body nested is
      package o is
        generic (package q is new between.nested generic map (<>));
        constant c : integer := q.c;
      end package;
    end package body;
    function f return integer is
    begin
      return s.c;
    end function;
  end package body;
  package x is new outer generic map (z => 1);
  package x_nested is new x.nested generic map (w => n);
  package x_sibling is new x.sibling generic map (y => 11);
  package x_takes is new x.takes generic map (q => x_sibling);
  package y_nested is new between.nested generic map (w => n);
  constant in_body : integer := x.f + 1;
  constant in_nested : integer := x_nested.c + 1;
  constant in_generic : integer := x_takes.c;
  constant in_own_body : integer := y_nested.c;
begin
end architecture;
