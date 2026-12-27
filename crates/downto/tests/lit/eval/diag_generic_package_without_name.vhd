-- A generic package that lost its name to a syntax error is a generic package
-- still: what it declares is elaborated with its instances alone (LRM
-- 14.4.2.9), and is not of the instance around it. The interface package here
-- is of a package around the nameless one: taken for a declaration of its own
-- actual, it leads back to itself without end.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.top(a).outer.nested.c : deferred (generic)
-- CHECK-NEXT: constant work.top(a).outer.nested.?.c : deferred (generic)
-- CHECK-NEXT: constant work.top(a).outer.nested.?.d : deferred (generic)
-- CHECK-NOT: error
-- CHECK: error[DT0101]: expected an identifier
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
  package outer is
    generic (z : integer := 1);
    package nested is
      generic (w : integer := 1);
      constant c : integer := w;
    end package;
  end package;
  package between is new outer generic map (z => 1);
  package body outer is
    package body nested is
      package is
        generic (package q is new between.nested generic map (<>));
        constant c : integer := q.c;
        constant d : integer := z + w + c;
      end package;
    end package body;
  end package body;
  constant after_it : integer := 7;
begin
end architecture;
