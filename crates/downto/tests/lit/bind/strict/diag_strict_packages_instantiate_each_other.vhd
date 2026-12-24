-- Under --strict, an instance of a package that holds, through the bodies of
-- the packages it instantiates, an instance of the same package again is the
-- deviation DT0916: the package it is equivalent to would have no end (LRM
-- 4.9). Each instantiation on the cycle is reported, one in a subprogram and
-- one through an alias included; package d is on no cycle.
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:195..196: error[DT0916]: package work.b is instantiated inside package work.a, and its instances hold instances of package work.a in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NEXT: t.vhd:298..299: error[DT0916]: package work.c is instantiated inside package work.b, and its instances hold instances of package work.b in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NEXT: t.vhd:423..424: error[DT0916]: package work.a is instantiated inside package work.c, and its instances hold instances of package work.c in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package a is
  generic (k : integer);
end package;
package b is
  generic (k : integer);
end package;
package c is
  generic (k : integer);
end package;
package body a is
  package i is new work.b generic map (k => 1);
end package body;
package body b is
  procedure p is
    package i is new work.c generic map (k => 1);
  begin
  end procedure;
end package body;
package body c is
  alias h is work.a;
  package i is new h generic map (k => 1);
end package body;
package d is
  generic (k : integer);
end package;
package body d is
  package i is new work.a generic map (k => 1);
end package body;
